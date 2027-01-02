#!/usr/bin/env python3
"""Release only the packages of the kit that changed.

Every package in this checkout carries the version of the kit, but a package is
published with that number only in a release in which it changed. The others
stay at the version of their last release, and `[workspace.dependencies]` names
that version as the lowest one that fits. A few packages are published in every
release: the ones an app or a person names with the version of the kit.

    python3 scripts/kit.py status              what would be published, changes nothing
    python3 scripts/kit.py prepare [--version] write the lowest versions and the lock files
    python3 scripts/kit.py publish             publish what `prepare` decided

`status` and `prepare` compare the packages of this checkout, packed the way
Cargo publishes them, with the ones on the registry.
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import urllib.error
import urllib.request

import release
from release import ROOT, check, line, number

# Published in every release with the version of the kit. An app names the
# first three with an exact version, and every `rnkit upgrade`, also the one
# of an older CLI, writes the number of the newest `rnkit` there. The CLI and
# its parts write and compare that same number. A game names the engine with an
# exact version, and the CLI installs the tools for games with its own.
TOOLS = ("rnkit-studio", "rnkit-game-build", "rnkit-game-profiler",
         "rnkit-asset-compiler", "rnkit-shader-compiler")
ALWAYS = ("rust-native-kit", "rnkit-test", "rnkit-platform", "rnkit-game",
          "rnkit", "rnkit-build", "rnkit-dev", "rnkit-api") + TOOLS
INDEX = os.environ.get("KIT_INDEX", "https://index.crates.io/").rstrip("/") + "/"
DOWNLOAD = os.environ.get("KIT_DOWNLOAD", "https://static.crates.io/crates/{name}/{name}-{version}.crate")
# A rehearsal publishes into a folder that a local copy of the registry serves.
REHEARSAL = os.environ.get("KIT_PUBLISH_DIR")
AGENT = {"User-Agent": "kit-release-script"}
IGNORED = {".cargo_vcs_info.json", "Cargo.lock"}
TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def kit(name):
    return name == "rust-native-kit" or name == "rnkit" or name.startswith("rnkit-")


def fetch(url):
    request = urllib.request.Request(url, headers=AGENT)
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def index_path(name):
    if len(name) <= 2:
        return f"{len(name)}/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[:2]}/{name[2:4]}/{name}"


def published(name):
    """Versions on the registry that were not taken back, lowest first."""
    try:
        text = fetch(INDEX + index_path(name)).decode()
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return []
        raise
    rows = [json.loads(row) for row in text.splitlines() if row.strip()]
    return sorted((row["vers"] for row in rows if not row.get("yanked")), key=number)


def packages():
    data = release.cargo_metadata(ROOT, "--no-deps")
    version = release.read(ROOT / "Cargo.toml")["workspace"]["package"]["version"]
    found = {}
    for package in data["packages"]:
        directory = Path(package["manifest_path"]).parent.relative_to(ROOT).as_posix()
        if package["publish"] == [] or directory.startswith("examples/"):
            continue
        check(kit(package["name"]), f"Unexpected package {package['name']}")
        check(package["version"] == version, f"{package['name']} does not carry the version of the kit")
        found[package["name"]] = package
    check(set(ALWAYS) <= set(found), "A package of every release is missing")
    return version, found


def members(archive):
    """Files of a .crate without the folder that Cargo puts them in."""
    files = {}
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar:
            if member.isfile():
                files[member.name.split("/", 1)[1]] = tar.extractfile(member).read()
    return files


def requirement(text):
    """What a requirement asks for, apart from the release that wrote it."""
    text = text.strip()
    exact = text.startswith("=")
    bare = text.lstrip("=^ ")
    try:
        return ("=" if exact else "^") + line(bare if bare.count(".") == 2 else bare + ".0" * (2 - bare.count(".")))
    except ValueError:
        return text


def manifest(data):
    """A published Cargo.toml without the two things every release rewrites:
    its own version, and the lowest version of each other package of the kit."""
    doc = tomllib.loads(data.decode())
    doc.get("package", {}).pop("version", None)

    def loosen(table):
        for name, entry in table.items():
            real = entry.get("package", name) if isinstance(entry, dict) else name
            if not kit(real):
                continue
            if isinstance(entry, dict) and "version" in entry:
                entry["version"] = requirement(entry["version"])
            elif isinstance(entry, str):
                table[name] = requirement(entry)

    for table in TABLES:
        loosen(doc.get(table, {}))
    for target in doc.get("target", {}).values():
        for table in TABLES:
            loosen(target.get(table, {}))
    return doc


def differences(ours, theirs):
    """Names of the files in which the package of this checkout is not the published one."""
    one, other = members(ours), members(theirs)
    names = (set(one) | set(other)) - IGNORED
    changed = []
    for name in sorted(names):
        if name not in one or name not in other:
            changed.append(name)
        elif name == "Cargo.toml":
            if manifest(one[name]) != manifest(other[name]):
                changed.append(name)
        elif one[name] != other[name]:
            changed.append(name)
    return changed


def download(name, version, cache):
    path = cache / f"{name}-{version}.crate"
    if not path.is_file():
        cache.mkdir(parents=True, exist_ok=True)
        path.write_bytes(fetch(DOWNLOAD.format(name=name, version=version)))
    return path


def survey(work):
    """Pack this checkout and compare every package with its last release."""
    version, found = packages()
    release.pack(work / "packed")
    archives = work / "packed" / "archives"
    rows = {}
    for name in sorted(found):
        versions = published(name)
        row = {"published": versions[-1] if versions else None, "files": [], "release": name in ALWAYS}
        if not versions:
            row["release"] = True
            row["files"] = ["(not on the registry yet)"]
        else:
            check(number(versions[-1]) <= number(version),
                  f"{name} {versions[-1]} on the registry is later than this checkout")
            if versions[-1] == version:
                # This release already published it.
                row["release"] = False
                row["done"] = True
            elif line(versions[-1]) != line(version):
                # Even a byte-identical leaf needs a compatible version for
                # the new line. Older apps must not resolve its new siblings.
                row["release"] = True
                row["files"] = ["(first release on this version line)"]
            else:
                theirs = download(name, versions[-1], work / "registry")
                row["files"] = differences(archives / f"{name}-{version}.crate", theirs)
                row["release"] = row["release"] or bool(row["files"])
        row["lowest"] = version if row["release"] or row.get("done") else row["published"]
        rows[name] = row
    return version, found, rows


def report(version, rows):
    going = [name for name, row in rows.items() if row["release"]]
    print(f"The kit is {version}. {len(going)} of {len(rows)} packages go into this release.")
    for name in going:
        row = rows[name]
        why = ", ".join(row["files"][:4]) + (" ..." if len(row["files"]) > 4 else "")
        if not why:
            why = "published in every release"
        print(f"  {name:26} {row['published'] or '-':>8} -> {version}   {why}")
    done = [name for name, row in rows.items() if row.get("done")]
    if done:
        print(f"Already published as {version}: {', '.join(done)}")
    kept = sorted({row["published"] for row in rows.values() if not row["release"] and not row.get("done")})
    print(f"The others stay as they are on the registry ({', '.join(kept) or 'none'}).")


FLOOR = re.compile(r'^(?P<name>[A-Za-z0-9_-]+) = \{ version = "(?P<version>[^"]+)", path = ', re.M)


def floors():
    text = (ROOT / "Cargo.toml").read_text()
    return {m["name"]: m["version"] for m in FLOOR.finditer(text) if kit(m["name"])}


def behind(rows):
    """Entries of [workspace.dependencies] that do not name what the registry will hold."""
    written = floors()
    return {name: (written[name], row["lowest"]) for name, row in rows.items()
            if name in written and written[name] != row["lowest"]}


def write_floors(rows):
    path = ROOT / "Cargo.toml"
    text = path.read_text()

    def swap(match):
        row = rows.get(match["name"])
        if row is None:
            return match[0]
        return f'{match["name"]} = {{ version = "{row["lowest"]}", path = '

    updated = FLOOR.sub(swap, text)
    named = {m["name"] for m in FLOOR.finditer(updated)}
    # Nothing depends on the CLI and its tools, so they have no entry.
    missing = set(rows) - {"rnkit", *TOOLS} - named
    check(not missing, f"No entry in [workspace.dependencies] for {sorted(missing)}")
    if updated != text:
        path.write_text(updated)
    for folder in (ROOT, ROOT / "vm"):
        subprocess.run(["cargo", "metadata", "--format-version", "1"], cwd=folder,
                       check=True, stdout=subprocess.DEVNULL)


def set_version(version):
    path = ROOT / "Cargo.toml"
    text = path.read_text()
    pattern = re.compile(r'(\[workspace\.package\]\nversion = ")[^"]+(")')
    check(len(pattern.findall(text)) == 1, "Cannot find the version of the kit")
    path.write_text(pattern.sub(rf"\g<1>{version}\g<2>", text))


def initial_floors(current, wanted):
    # A path dependency also has to satisfy its registry requirement before
    # Cargo will read the workspace, including private SDK build inputs.
    if line(current) == line(wanted):
        return {}
    return {name: {"lowest": wanted} for name in floors()}


def order(names, found):
    """Publish a package after the ones of this release that it needs."""
    names = set(names)
    result, state = [], {}

    def visit(name, trail):
        if state.get(name) == 2:
            return
        check(state.get(name) != 1, "Packages need each other: " + " -> ".join(trail + [name]))
        state[name] = 1
        for dependency in sorted(d["name"] for d in found[name]["dependencies"]
                                 if d.get("path") and d["name"] in names):
            visit(dependency, trail + [name])
        state[name] = 2
        result.append(name)

    # Older CLIs discover upgrades by searching for rnkit alone. As soon
    # as it is visible, init and upgrade request the matching app crates.
    # The CLI does not depend on rust-native-kit, so visit it last.
    for name in sorted(names - {"rnkit"}):
        visit(name, [])
    if "rnkit" in names:
        check("rnkit" not in result, "An app package depends on the CLI, which must publish last")
        visit("rnkit", [])
    return result


def index_row(archive):
    """The line that a registry keeps for a version, from the package itself."""
    files = members(archive)
    doc = tomllib.loads(files["Cargo.toml"].decode())
    dependencies = []

    def collect(table, kind, target):
        for name, entry in table.items():
            entry = {"version": entry} if isinstance(entry, str) else entry
            row = {"name": name, "req": entry.get("version", "*"),
                   "features": entry.get("features", []), "optional": entry.get("optional", False),
                   "default_features": entry.get("default-features", True),
                   "target": target, "kind": kind}
            if "package" in entry:
                row["package"] = entry["package"]
            dependencies.append(row)

    kinds = {"dependencies": "normal", "dev-dependencies": "dev", "build-dependencies": "build"}
    for table, kind in kinds.items():
        collect(doc.get(table, {}), kind, None)
    for target, tables in doc.get("target", {}).items():
        for table, kind in kinds.items():
            collect(tables.get(table, {}), kind, target)
    return {"name": doc["package"]["name"], "vers": doc["package"]["version"], "deps": dependencies,
            "cksum": hashlib.sha256(archive.read_bytes()).hexdigest(),
            "features": doc.get("features", {}), "yanked": False}


def rehearse_publish(name, version, work):
    """Pack the package as `cargo publish` would, against the registry that
    Cargo is configured for, and put it where the local copy serves it."""
    # Cargo reads the copy of the registry from a home of its own.
    env = dict(os.environ)
    if os.environ.get("KIT_CARGO_HOME"):
        env["CARGO_HOME"] = os.environ["KIT_CARGO_HOME"]
    result = subprocess.run(["cargo", "package", "-p", name, "--no-verify", "--allow-dirty",
                             "--target-dir", work / "published"], cwd=ROOT, env=env,
                            capture_output=True, text=True)
    check(result.returncode == 0, f"Packing {name} failed:\n{result.stderr[-2000:]}")
    archive = work / "published" / "package" / f"{name}-{version}.crate"
    target = Path(REHEARSAL)
    (target / "crates").mkdir(parents=True, exist_ok=True)
    shutil.copyfile(archive, target / "crates" / archive.name)
    rows = target / "index" / index_path(name)
    rows.parent.mkdir(parents=True, exist_ok=True)
    with rows.open("a") as out:
        out.write(json.dumps(index_row(archive), separators=(",", ":")) + "\n")


def cargo_publish(name):
    late = 0
    while True:
        result = subprocess.run(["cargo", "publish", "-p", name, "--no-verify"],
                                cwd=ROOT, capture_output=True, text=True)
        output = result.stdout + result.stderr
        if result.returncode == 0 or "already exists" in output:
            return
        # The index can answer for a short while without a version that was
        # published a moment ago, although Cargo already saw it once.
        if "failed to select a version for the requirement" in output and late < 20:
            late += 1
            print(f"  the index does not list a package of this release yet, trying again ({late})", flush=True)
            time.sleep(30)
            continue
        wait = re.search(r"try again after (.+? GMT)", output)
        if "429" in output or wait:
            seconds = 600
            if wait:
                from email.utils import parsedate_to_datetime
                from datetime import datetime, timezone
                seconds = max(30, (parsedate_to_datetime(wait[1]) - datetime.now(timezone.utc)).total_seconds() + 15)
            print(f"  the registry asks to wait {int(seconds)} s", flush=True)
            time.sleep(seconds)
            continue
        raise ValueError(f"Publishing {name} failed:\n{output[-3000:]}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("status", help="Show what this release would publish")
    prepare = commands.add_parser("prepare", help="Write the lowest versions that fit and the lock files")
    prepare.add_argument("--version", help="The version of the kit for this release. Default: one patch after rnkit on the registry")
    commands.add_parser("publish", help="Publish the packages that changed and the ones of every release")
    options = parser.parse_args()
    try:
        with tempfile.TemporaryDirectory(prefix="kit-release-") as scratch:
            work = Path(scratch)
            if options.command == "prepare":
                newest = published("rnkit")
                current = release.read(ROOT / "Cargo.toml")["workspace"]["package"]["version"]
                wanted = options.version
                if wanted is None and newest and number(current) <= number(newest[-1]):
                    major, minor, patch = number(newest[-1])
                    wanted = f"{major}.{minor}.{patch + 1}"
                if wanted and wanted != current:
                    check(not newest or number(wanted) > number(newest[-1]),
                          f"rnkit {newest[-1]} is on the registry already")
                    set_version(wanted)
                    # Every lowest version must still fit before Cargo reads the workspace.
                    write_floors(initial_floors(current, wanted))
            version, found, rows = survey(work)
            if options.command == "status":
                report(version, rows)
                stale = behind(rows)
                if stale:
                    print(f"Run prepare: [workspace.dependencies] is behind for {len(stale)} packages.")
                return 0
            if options.command == "prepare":
                write_floors(rows)
                report(version, rows)
                print("Wrote Cargo.toml and the lock files. Test, commit, then publish.")
                return 0
            going = order([name for name, row in rows.items() if row["release"]], found)
            wrong = behind(rows)
            check(not wrong, f"Run prepare and commit first. Lowest versions differ: {wrong}")
            if not REHEARSAL:
                dirty = subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT, text=True)
                check(not dirty.strip(), "Commit everything before publishing")
            report(version, rows)
            for position, name in enumerate(going, 1):
                print(f"[{position}/{len(going)}] {name} {version}", flush=True)
                if REHEARSAL:
                    rehearse_publish(name, version, work)
                else:
                    cargo_publish(name)
            print(f"Published {len(going)} packages as {version}.")
            return 0
    except (ValueError, subprocess.CalledProcessError, urllib.error.URLError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())

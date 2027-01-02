#!/usr/bin/env python3
"""Exercise local .crate archives without publishing or changing Cargo's global config.

Run from a checkout with Python 3.11+ and Cargo. 'pack' and 'verify' use the
local Cargo cache. The external builds can use the ordinary platform tool caches.
"""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
TARGETS = ("macos", "ios", "android", "windows", "web")
LIB = "rust-native-kit"
CLI = "rnkit"


def check(condition, message):
    if not condition:
        raise ValueError(message)


def number(version):
    """The three numbers of a version, to tell which of two is later."""
    parts = version.split("-")[0].split(".")
    check(len(parts) == 3 and all(p.isdigit() for p in parts), f"Invalid version {version}")
    return tuple(int(p) for p in parts)


def line(version):
    """The first numbers of a version: releases that share them work together."""
    major, minor, _ = number(version)
    return f"0.{minor}" if major == 0 else str(major)


def fingerprint(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()


def read(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def cargo_metadata(root, *args):
    command = ["cargo", "metadata", "--format-version", "1", "--offline", *args]
    return json.loads(subprocess.check_output(command, cwd=root))


def configuration(paths):
    def line(name, path):
        return f'{name} = {{ path = {json.dumps(path.as_posix())} }}\n'
    return "[patch.crates-io]\n" + "".join(line(k, paths[k]) for k in sorted(paths))


def sdk_inputs():
    items = [
        "Cargo.toml", "Cargo.lock",
        "platforms/apple/api-ios.tsv", "platforms/apple/api-macos.tsv",
        "platforms/web/api.tsv", "platforms/web/api-js.tsv", "platforms/web/api.overloads.tsv",
        "docs/sdk.md",
        "scripts/pictures/app.rs", "scripts/pictures/ui.rs", "scripts/pictures/prepare.py",
        "scripts/layout/prepare.py",
        "scripts/inbox/prepare.py", "examples/counter/photos.py",
        "examples/counter/hosts/android/src/debug/res/xml/rnkit_local_images.xml",
    ]
    for name in ("pages", "insets"):
        items.extend((f"scripts/layout/{name}.rs", f"scripts/layout/{name}_ui.rs"))
    # API search links to the actual sources of examples outside the crates.
    sources = (ROOT / "examples/counter/src").rglob("*.rs")
    items += sorted(p.relative_to(ROOT).as_posix() for p in sources)
    return {name: fingerprint(ROOT / name) for name in items}


def release_env(working):
    # Do not include the archive verifier's source checkout in release panics.
    env = dict(os.environ)
    flags = env.get("CARGO_ENCODED_RUSTFLAGS")
    if flags is None:
        flags = "\x1f".join(f for f in env.get("RUSTFLAGS", "").split(" ") if f)
    roots = [Path.home(), working, working / "sources"]
    roots.extend(Path(env[key]).resolve() for key in ("CARGO_HOME", "RUSTUP_HOME") if key in env)
    flags += "".join(f"\x1f--remap-path-prefix={p}=." for p in sorted(set(roots), key=lambda p: len(str(p))))
    env["CARGO_ENCODED_RUSTFLAGS"] = flags.lstrip("\x1f")
    return env


# Only this checkout uses these: its tests, and its own build of the Studio.
PRIVATE = ("platforms/web/rnkit-web-sdk/tests/browser", "tools/rnkit-heap-count",
           "tools/rnkit-studio/hosts/windows")


def members():
    metadata = cargo_metadata(ROOT, "--no-deps", "--locked")
    version = read(ROOT / "Cargo.toml")["workspace"]["package"]["version"]
    packages = {}
    private = []
    for p in metadata["packages"]:
        name = p["name"]
        path = Path(p["manifest_path"]).parent
        relative = path.relative_to(ROOT).as_posix()
        if relative.startswith("examples/") or relative in PRIVATE:
            private.append(name)
            continue
        check(name in (LIB, CLI) or name.startswith("rnkit-"), f"Unexpected SDK package {name}")
        check(name not in packages, f"Duplicate SDK package {name}")
        check(p["description"] and p["repository"], f"Missing package metadata for {name}")
        check(p["version"] == version, f"Mixed SDK versions in {name}")
        packages[name] = p

    for name, p in packages.items():
        for dep in p["dependencies"]:
            if not dep.get("path"):
                continue
            target = dep["name"]
            if target in private and dep["kind"] == "dev" and dep["req"] == "*":
                # Cargo leaves a test dependency without a version out of the package.
                continue
            check(target in packages, f"Undistributed dependency of {name}: {target}")
            # A package is published only in a release in which it changed.
            # Another one names the version of its last release as the lowest
            # that fits, and takes any later one of the same line.
            floor = dep["req"].removeprefix("^")
            check(dep["req"].startswith("^") and line(floor) == line(version)
                  and number(floor) <= number(version),
                  f"{name} must take {target} from a version of {line(version)}, not {dep['req']}")
            expected = Path(packages[target]["manifest_path"]).parent
            check(Path(dep["path"]).samefile(expected), f"{name} has another copy of {target}")
    return version, packages, private


def pack(out):
    version, packages, private = members()
    out.mkdir(parents=True)
    # Cargo ordinarily looks in the public index when constructing each
    # package's lockfile. Resolve unpublished siblings only for this command.
    overrides = out / "work" / "paths.toml"
    write(overrides, configuration({
        k: Path(p["manifest_path"]).parent for k, p in packages.items()
    }))
    cmd = ["cargo", "package", "--config", overrides, "--target-dir", out / "work",
           "--offline", "--locked", "--allow-dirty", "--no-verify", "--workspace"]
    for name in private:
        cmd.extend(["--exclude", name])
    log = out / "work" / "package.log"
    with log.open("wb") as stream:
        result = subprocess.run(cmd, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
    check(result.returncode == 0, f"Cargo packaging failed. See {log}")
    source = out / "work" / "package"
    archives = out / "archives"
    archives.mkdir()
    manifest = {"schema": 1, "version": version, "packages": {}, "inputs": sdk_inputs()}
    for name, package in sorted(packages.items()):
        path = source / f"{name}-{version}.crate"
        size = path.stat().st_size
        check(0 < size <= 10_000_000, f"Review compressed size for {name}: {size} bytes")
        manifest["packages"][name] = {
            "bytes": size, "sha256": fingerprint(path),
            "directory": Path(package["manifest_path"]).parent.relative_to(ROOT).as_posix(),
            "license": package["license"] or package["license_file"],
            "publishingDisabled": package["publish"] == [],
        }
        shutil.copyfile(path, archives / path.name)
    write(archives / "packages.json", json.dumps(manifest, indent=2) + "\n")
    unresolved = sum(not item["license"] for item in manifest["packages"].values())
    print(f"Packed {len(packages)} local archives in {archives}. "
          f"Packages awaiting a license decision: {unresolved}.")


def unpack(archives, working):
    """Unpack only ordinary files within the crate's expected prefix."""
    manifest = json.loads((archives / "packages.json").read_text())
    check(manifest["schema"] == 1, "Unknown package manifest schema")
    version = manifest["version"]
    check(isinstance(version, str) and version.isascii() and version
          and all(c.isalnum() or c in ".-+" for c in version), "Invalid version")
    working.mkdir(parents=True)
    paths = {}
    for name, info in manifest["packages"].items():
        check((name in (LIB, CLI) or name.startswith("rnkit-")) and name.isascii()
              and all(c.isalnum() or c == "-" for c in name), "Invalid package name")
        prefix = f"{name}-{version}"
        source = archives / (prefix + ".crate")
        check(source.stat().st_size == info["bytes"] and fingerprint(source) == info["sha256"],
              f"Checksum mismatch for {name}")
        paths[name] = Path("sources") / prefix
        root = working / paths[name]
        with tarfile.open(source, "r:gz") as archive:
            for member in archive:
                parts = PurePosixPath(member.name).parts
                check(member.isfile() and len(parts) > 1 and parts[0] == prefix
                      and ".." not in parts and "\\" not in member.name and ":" not in member.name,
                      f"Unexpected archive member {member.name}")
                dst = root.joinpath(*parts[1:])
                dst.parent.mkdir(exist_ok=True, parents=True)
                with dst.open("xb") as output:
                    shutil.copyfileobj(archive.extractfile(member), output)
        normalized = read(root / "Cargo.toml")["package"]
        check(normalized["version"] == version and normalized["name"] == name,
              f"Unexpected Cargo manifest for {name}")
        check((root / "Cargo.lock").is_file(), f"Missing package lockfile for {name}")
    # Paths are relative to the directory containing .cargo, even after
    # transferring this directory to another machine.
    write(working / ".cargo/config.toml", configuration(paths))
    return paths


def verify(archives, working, targets, optimized):
    paths = unpack(archives, working)
    cli = working / paths[CLI]
    # There is no RNKit workspace here. The CLI uses only the normalized
    # manifests Cargo wrote and the local package files extracted above.
    profile = "release" if optimized else "debug"
    target_dir = working / "bin-build"
    command = ["cargo", "build", "--offline", "--locked", "--target-dir", target_dir]
    if optimized:
        command.append("--release")
    subprocess.run(command, cwd=cli, check=True, env=release_env(working) if optimized else None)
    exe = target_dir / profile / ("rnkit.exe" if os.name == "nt" else "rnkit")
    result = subprocess.check_output([exe, "api", "button", "--common", "--json"], cwd=working)
    check(any(x["name"] == "button" for x in json.loads(result)["results"]),
          "CLI was packaged without a usable API index")
    app = working / "Fresh App"
    subprocess.run([exe, "init", app, "--name", "reader", "--example", "reader", "--registry", "--ai",
                    "--targets", ",".join(TARGETS)], cwd=working, check=True)
    check("path =" not in (app / "Cargo.toml").read_text(), "App contains a local path")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=app, check=True)
    data = cargo_metadata(app, "--locked")
    selected = set()
    for p in data["packages"]:
        if p["name"] in paths:
            name = p["name"]
            selected.add(name)
            actual = Path(p["manifest_path"]).parent
            check(actual.samefile(working / paths[name]), f"{name} came from {actual}")
    check({LIB, "rnkit-android", "rnkit-ios", "rnkit-macos", "rnkit-web", "rnkit-windows"} <= selected,
          "The generated app does not reach all five adapters")
    # `rnkit` turns on features that the app does not name. What they reach
    # must be in the lock file too: Cargo otherwise picks those packages again
    # on every build from its cached index, and an upgrade breaks the build.
    apart = {CLI, "rnkit-api", "rnkit-build", "rnkit-codegen", "rnkit-dev", "rnkit-ui-test", "rnkit-web-sdk"}
    # A generated app opts into these clients explicitly. Verify both the
    # minimal dependency graph and a second graph with all transports enabled.
    clients = {"rnkit-http", "rnkit-query", "rnkit-websocket", "rnkit-grpc"}
    # An app that uses one of these names it, and Cargo then locks it.
    extras = {
        "rnkit-av", "rnkit-crash", "rnkit-editor", "rnkit-gl", "rnkit-media", "rnkit-output", "rnkit-push",
        "rnkit-raster", "rnkit-scores", "rnkit-store", "rnkit-webview",
    }
    # The game engine and its tools. An app without a game must not carry them.
    engine = {name for name in paths if name.startswith("rnkit-game")} | {
        "rnkit-asset-compiler", "rnkit-gpu", "rnkit-particles", "rnkit-physics2d", "rnkit-physics3d",
        "rnkit-render", "rnkit-render2d", "rnkit-render3d", "rnkit-shader", "rnkit-shader-compiler", "rnkit-studio",
    }
    check(not selected.intersection(engine), "The starter brings in the game engine")
    check(not selected.intersection(clients), "The starter enables optional network clients")
    unlocked = sorted(set(paths) - selected - apart - clients - extras - engine)
    check(not unlocked, f"The lock file of a new app lacks {', '.join(unlocked)}")
    print(f"The app resolved {len(selected)} SDK packages using only the unpacked sources.", flush=True)
    subprocess.run([exe, "test", "--locked"], cwd=app, check=True)
    for target in targets:
        command = [exe, "build", "--locked", "--target", target]
        if optimized:
            command.append("--release")
        subprocess.run(command, cwd=app, check=True)
    manifest = app / "Cargo.toml"
    original = manifest.read_text()
    original_lock = (app / "Cargo.lock").read_bytes()
    enabled = re.sub(r'(?m)^rust-native-kit = "(=[0-9.]+)"$',
                     r'rust-native-kit = { version = "\1", features = ["http", "query", "websocket", "grpc", "network"] }',
                     original)
    check(enabled != original, "Could not enable network clients in the packaged test app")
    try:
        write(manifest, enabled)
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=app, check=True)
        graph = cargo_metadata(app, "--locked")
        wanted = clients | {"rnkit-network"}
        chosen = set()
        for package in graph["packages"]:
            name = package["name"]
            if name in wanted:
                actual = Path(package["manifest_path"]).parent
                check(actual.samefile(working / paths[name]), f"{name} came from {actual}")
                chosen.add(name)
        check(chosen == wanted, f"Missing networking packages {wanted - chosen}")
        subprocess.run(["cargo", "check", "--offline", "--locked"], cwd=app, check=True)
    finally:
        write(manifest, original)
        (app / "Cargo.lock").write_bytes(original_lock)
    print(f"Verified the generated app in {app}")


def contents(root):
    """Record regular files relative to the SDK. Paths are portable across hosts."""
    result = {}
    for item in sorted(root.rglob("*")):
        check(not item.is_symlink(), f"Unexpected symbolic link {item.name}")
        if item.is_dir():
            continue
        name = item.relative_to(root).as_posix()
        check(item.is_file(), f"Unexpected file type {name}")
        if name not in {"rnkit-sdk.json", "rnkit-files.json"} and item.name != ".DS_Store":
            result[name] = fingerprint(item)
    return result


def write_inventory(root, stamp):
    # rnkit-api reads only this small marker during SDK discovery. Keep the
    # per-file hashes separate even for SDKs with many generated APIs.
    inventory = root / "rnkit-files.json"
    write(inventory, json.dumps(contents(root), indent=2) + "\n")
    marker = json.dumps(dict(stamp, inventorySha256=fingerprint(inventory)), indent=2) + "\n"
    check(len(marker.encode("utf-8")) <= 4096, "SDK marker exceeds the CLI's 4096 byte limit")
    write(root / "rnkit-sdk.json", marker)


def inspect_bundle(root):
    """Verify a fresh extraction before invoking any code in it."""
    marker, inventory = root / "rnkit-sdk.json", root / "rnkit-files.json"
    check(not marker.is_symlink() and marker.is_file() and marker.stat().st_size <= 4096,
          "Invalid or missing SDK marker")
    stamp = json.loads(marker.read_text(encoding="utf-8"))
    check(stamp.get("schema") == 1 and not inventory.is_symlink() and inventory.is_file()
          and stamp.get("inventorySha256") == fingerprint(inventory), "Missing or altered SDK file inventory")
    files = json.loads(inventory.read_text(encoding="utf-8"))
    check(isinstance(files, dict) and files, "Invalid SDK file inventory")
    actual = contents(root)
    for name, sha in files.items():
        check(actual.get(name) == sha, f"Missing or altered SDK file {name}")
    extra = sorted(actual.keys() - files.keys())
    check(not extra, f"Unexpected SDK files: {extra[:3]}")
    cli = "bin/rnkit.exe" if stamp["host"].endswith("windows-msvc") else "bin/rnkit"
    check(actual.get(cli) == stamp["cliSha256"], "Mismatched CLI checksum")
    return stamp


def write_bundle(folder, target):
    # Use portable modes and a stable order. Cargo archive timestamps and
    # local owner names must not affect the bytes of a distribution.
    with target.open("xb") as output:
        with gzip.GzipFile(filename="", mode="wb", fileobj=output, mtime=0, compresslevel=6) as stream:
            with tarfile.open(fileobj=stream, mode="w|", format=tarfile.PAX_FORMAT) as archive:
                for path in sorted(folder.rglob("*")):
                    check(not path.is_symlink(), f"Unexpected symbolic link {path.name}")
                    if path.is_dir():
                        continue
                    name = path.relative_to(folder).as_posix()
                    entry = tarfile.TarInfo("rnkit/" + name)
                    entry.size = path.stat().st_size
                    entry.mode = 0o755 if name in ("bin/rnkit", "bin/rnkit.exe") else 0o644
                    with path.open("rb") as data:
                        archive.addfile(entry, data)


def archive_source(archive):
    """Verify the bytes shipped to one host, without extracting or running them."""
    sha = fingerprint(archive)
    sidecar = archive.with_name(archive.name + ".sha256")
    check(sidecar.read_text(encoding="ascii").strip() == f"{sha}  {archive.name}",
          f"Wrong checksum or archive name: {archive.name}")
    files = {}
    metadata = {}
    with tarfile.open(archive, "r|gz") as stream:
        for entry in stream:
            name = entry.name.removeprefix("rnkit/")
            check(entry.isfile() and name and entry.name == "rnkit/" + name and "\\" not in name
                  and not {".", "..", ""}.intersection(name.split("/")), f"Invalid SDK entry {entry.name}")
            check(name not in files and name not in metadata, f"Repeated SDK entry {name}")
            with stream.extractfile(entry) as source:
                if name in {"rnkit-sdk.json", "rnkit-files.json"}:
                    if name == "rnkit-sdk.json":
                        check(entry.size <= 4096, "Oversized SDK marker")
                    metadata[name] = source.read()
                else:
                    files[name] = hashlib.file_digest(source, "sha256").hexdigest()
    check(len(metadata) == 2, "Missing SDK marker or inventory")
    stamp = json.loads(metadata["rnkit-sdk.json"])
    inventory = metadata["rnkit-files.json"]
    check(isinstance(stamp, dict) and stamp.get("schema") == 1 and
          all(isinstance(stamp.get(k), str) and stamp[k] for k in ("host", "version", "packagesSha256")),
          "Invalid SDK marker")
    check(hashlib.sha256(inventory).hexdigest() == stamp.get("inventorySha256")
          and files == json.loads(inventory), f"SDK inventory mismatch in {archive.name}")
    host = stamp["host"]
    cli = "bin/rnkit.exe" if host.endswith("windows-msvc") else "bin/rnkit"
    check(cli in files and files.pop(cli) == stamp.get("cliSha256") and files, f"Incorrect CLI for {host}")
    return stamp, files, {"archive": archive.name, "bytes": archive.stat().st_size, "host": host,
                          "sha256": sha, "cliSha256": stamp["cliSha256"]}


def compare_sdks(archives):
    """Require one identical source tree across host-specific SDKs."""
    check(len(archives) >= 2, "Provide at least two host SDKs")
    stamp, files, first = archive_source(archives[0])
    builds = [first]
    hosts = {stamp["host"]}
    for archive in archives[1:]:
        other, sources, build = archive_source(archive)
        check(other["host"] not in hosts, f"Repeated host {other['host']}")
        for key in ("version", "packagesSha256"):
            check(stamp[key] == other[key], f"Different SDK {key} in {archive.name}")
        if files != sources:
            changed = [k for k in sorted(files.keys() | sources.keys()) if files.get(k) != sources.get(k)]
            raise ValueError(f"Different SDK sources in {archive.name}: {changed[:3]}")
        hosts.add(other["host"])
        builds.append(build)
    return {"schema": 1, "version": stamp["version"], "packagesSha256": stamp["packagesSha256"],
            "commonFiles": len(files),
            "commonSha256": hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest(),
            "builds": builds}


def portable_workspace(archives, unpacked, paths, dest):
    manifest = json.loads((archives / "packages.json").read_text(encoding="utf-8"))
    version, packages, _ = members()
    check(sdk_inputs() == manifest.get("inputs"), "SDK inputs changed since packing")
    check(version == manifest["version"] and set(paths) == packages.keys(), "SDK package set changed")
    dirs = []
    for name, package in sorted(packages.items()):
        relative = Path(package["manifest_path"]).parent.relative_to(ROOT).as_posix()
        check(manifest["packages"][name]["directory"] == relative, f"SDK layout changed for {name}")
        dirs.append(relative)
        src = unpacked / paths[name]
        dst = dest / relative
        # SDK path dependencies live in the original workspace. Preserve
        # the exact same packaged contents and restore Cargo's original manifest.
        shutil.copytree(src, dst, ignore=shutil.ignore_patterns(
            "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"))
        shutil.copyfile(src / "Cargo.toml.orig", dst / "Cargo.toml")
    _, marker, rest = (ROOT / "Cargo.toml").read_text(encoding="utf-8").partition("[workspace.package]")
    check(marker, "Expected workspace.package in Cargo.toml")
    write(dest / "Cargo.toml", '[workspace]\nresolver = "3"\nmembers = '
          + json.dumps(sorted(dirs), indent=2) + "\n\n" + marker + rest)
    for name in manifest["inputs"]:
        if name == "Cargo.toml":
            continue
        output = dest / ("README.md" if name == "docs/sdk.md" else name)
        output.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, output)
    # Remove private members from the snapshot's lock, retaining pinned versions.
    metadata = cargo_metadata(dest)
    check(len(metadata["workspace_members"]) == len(paths), "Unexpected SDK workspace members")
    for p in metadata["packages"]:
        if p["name"] in paths:
            path = Path(p["manifest_path"]).parent
            check(path.samefile(dest / manifest["packages"][p["name"]]["directory"]),
                  "SDK uses external source paths")
    return version


def sdk(archives, cli, out, windows):
    check(cli.is_file() and cli.name == ("rnkit.exe" if windows or os.name == "nt" else "rnkit"),
          "Use a matching release CLI from the package verification build")
    out.mkdir(parents=True)
    with tempfile.TemporaryDirectory(prefix="rnkit-portable-") as d:
        temp = Path(d)
        unpacked = temp / "package-test"
        paths = unpack(archives, unpacked)
        root = temp / "sdk"
        version = portable_workspace(archives, unpacked, paths, root)
        if windows:
            # The Windows executable will be checked on its own host.
            with cli.open("rb") as exe:
                check(exe.read(2) == b"MZ", "Invalid Windows CLI")
                exe.seek(60)
                exe.seek(int.from_bytes(exe.read(4), "little"))
                check(exe.read(6) == b"PE\0\0\x64\x86", "Expected an x64 PE executable")
            host = "x86_64-pc-windows-msvc"
        else:
            rust = subprocess.check_output(["rustc", "-vV"], text=True)
            host = next(line.split()[1] for line in rust.splitlines() if line.startswith("host: "))
            actual = subprocess.check_output([cli, "--version"], text=True)
            check(actual.strip() == "rnkit " + version, "Mismatched CLI version")
        (root / "bin").mkdir()
        shutil.copyfile(cli, root / "bin" / cli.name)
        stamp = {"schema": 1, "version": version, "host": host,
                 "cliSha256": fingerprint(cli), "packagesSha256": fingerprint(archives / "packages.json")}
        write_inventory(root, stamp)
        output = out / f"rnkit-{version}-{host}.tar.gz"
        write_bundle(root, output)
    sha = fingerprint(output)
    write(out / (output.name + ".sha256"), f"{sha}  {output.name}\n")
    print(f"Local bundle {output}, {output.stat().st_size:,} bytes, sha256 {sha}")


def verify_catalog(report, version, *, simulator=False):
    """Mapping counts describe a whole installed inventory, including gaps."""
    expected = {"ios": {"apple", "swift"}}
    if not simulator:
        expected.update({"macos": {"apple", "swift"}, "android": {"android", "android-libraries"},
                         "web": {"web", "javascript", "web-overload"}, "windows": {"winui"}})
    check(report.get("schema") == 1 and report.get("version") == version
          and report.get("simulator") is simulator and report.get("runtime") == "unverified",
          "Incompatible binding summary")
    needed = {(target, layer) for target in expected for layer in expected[target]}
    for layer in report["layers"]:
        key = (layer["target"], layer["layer"])
        check(key in needed, f"Unexpected SDK layer {key}")
        needed.remove(key)
        rows, calls = layer["rows"], layer["calls"]
        check(rows["mapped"] > 0, f"Empty SDK layer {key}")
        for kind in ("total", "mapped", "review", "unbound"):
            check(sum(c[kind] for c in layer["byKind"].values()) == rows[kind]
                  and 0 <= calls[kind] <= rows[kind], f"Inconsistent SDK counts in {key}")
        for group in ("calls", "rows"):
            counts = layer[group]
            check(sum(counts[k] for k in ("mapped", "review", "unbound")) == counts["total"]
                  and sum(g[group] for g in layer["unboundReasons"]) == counts["unbound"],
                  f"Missing SDK gap breakdown in {key}")
    check(not needed, f"Missing SDK layers {sorted(needed)}")


# The names must match the commands in the installed guides. Check their
# discovery even on build hosts which cannot launch any of these targets.
SCENARIOS = {
    "reader": {"reader_pages": 30},
    "conversation": {"conversation": 27, "send_from_keyboard": 12},
    "list-tabs": {"list_edits": 45, "list_offset": 15, "scroll_axes": 15,
                  "reading_positions": 95, "swapping": 194},
}


def installed_catalog(exe, root, project, stamp):
    for flags in ([], ["--target", "ios", "--simulator"]):
        report = json.loads(subprocess.check_output([exe, "api", "--summary", "--json", *flags],
                                                    cwd=project))
        verify_catalog(report, stamp["version"], simulator=bool(flags))
    for target, query, layer in [
        ("ios", "PKDrawing.init(data:)", "swift"), ("macos", "NSButton", "apple"),
        ("android", "android.widget.Button", "android"), ("windows", "Button.Flyout", "winui"),
        ("web", "Reflect.get", "javascript"),
    ]:
        data = subprocess.check_output([exe, "api", query, "--native", "--target", target, "--json"],
                                       cwd=project)
        first = json.loads(data)["results"][0]
        check(first["layer"] == layer and (root / first["source"]).is_file(),
              f"Missing {layer} catalog in installed SDK")


def check_scenarios(example, listing):
    tests = [line.removesuffix(": test") for line in listing.splitlines() if line.endswith(": test")]
    check(sorted(tests) == sorted(SCENARIOS[example]), f"{example} UI test names changed: {tests}")


def check_ui(report, target, name, steps):
    ui = report.get("ui") or {}
    check(report.get("schema") == 1 and report.get("ok") is True and report.get("release") is True
          and report.get("target") == target and report.get("stage") == "complete"
          and ui.get("name") == name and ui.get("status") == "passed"
          and ui.get("completed") == ui.get("steps") == steps,
          f"{name} on {target} did not finish all {steps} release steps")
    if target == "android":
        check(ui.get("androidTestKey") is True, "Expected a test-signed copy of the Android APK")


def exercise_example(exe, root, project, stamp, example, targets, ui_args):
    name = {"reader": "reader", "conversation": "river", "list-tabs": "reading"}[example]
    selection = ["--example", example]
    subprocess.run([exe, "init", project, "--name", name, *selection, "--ai",
                    "--targets", ",".join(TARGETS)], cwd=root.parent, check=True)
    if example == "reader":
        installed_catalog(exe, root, project, stamp)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=project, check=True)
    graph = cargo_metadata(project, "--locked", "--filter-platform", stamp["host"])
    kit = next(p for p in graph["packages"] if p["name"] == LIB)
    check(Path(kit["manifest_path"]).samefile(root / "crates" / LIB / "Cargo.toml"),
          "Generated project picked a different SDK")
    context = json.loads(subprocess.check_output([exe, "context", "--json"], cwd=project))
    check({h["target"] for h in context["hosts"] if h["present"]} == set(TARGETS)
          and context["lock"]["status"] == "matching", f"Incomplete installed {example}")
    report = json.loads(subprocess.check_output([exe, "test", "--locked", "--json"], cwd=project))
    check(report.get("ok") is True and report["tests"]["passed"] > 0, f"No {example} unit tests ran")
    listing = subprocess.check_output(["cargo", "test", "--locked", "--test", "ui", "--",
                                       "--ignored", "--list", "--format", "terse"], cwd=project, text=True)
    check_scenarios(example, listing)
    for target in targets:
        if ui_args is None:
            subprocess.run([exe, "build", "--locked", "--release", "--target", target],
                           cwd=project, check=True)
            continue
        for case, steps in SCENARIOS[example].items():
            path = project / "target" / "rnkit" / "reports" / target / (case + ".json")
            path.parent.mkdir(exist_ok=True, parents=True)
            print(f"Running {case} on {target}, report at {path}", flush=True)
            with path.open("wb") as output:
                subprocess.run([exe, "test", case, "--target", target, "--release", "--locked",
                                "--json", *ui_args], stdout=output, cwd=project, check=True)
            check_ui(json.loads(path.read_bytes()), target, case, steps)


def driver_args(options):
    if not options.ui:
        check(not (options.device or options.browser or options.android_test_key),
              "Driver flags require --ui")
        return None
    check(len(options.target) == 1, "--ui requires exactly one --target")
    target, = options.target
    args = []
    if options.device:
        check(target in ("ios", "android"), "--device requires ios or android")
        args.extend(["--device", options.device])
    if options.browser:
        check(target == "web", "--browser requires web")
        args.extend(["--browser", options.browser])
    if target == "android":
        check(options.device and options.android_test_key,
              "Choose an Android emulator with --device and enable --android-test-key")
        args.append("--android-test-key")
    else:
        check(not options.android_test_key, "--android-test-key requires android")
    return args


def smoke(root, project, targets, *, all_examples=False, ui_args=None):
    """Check a previously extracted bundle, without relying on the original checkout."""
    stamp = inspect_bundle(root)
    exe = root / "bin" / ("rnkit.exe" if os.name == "nt" else "rnkit")
    check(exe.is_file(), "Choose a distribution for this host")
    check(subprocess.check_output([exe, "--version"], text=True).strip() == "rnkit " + stamp["version"],
          "Mismatched SDK version")
    check(not project.exists() and not project.is_relative_to(root), "Use a new directory outside the SDK")
    if all_examples:
        project.mkdir(parents=True)
        for example in SCENARIOS:
            exercise_example(exe, root, project / example, stamp, example, targets, ui_args)
    else:
        exercise_example(exe, root, project, stamp, "reader", targets, ui_args)
    print(f"Tested relocated SDK, all five native catalogs and generated apps at {project}")


def refresh():
    command = ["cargo", "build", "--offline", "--locked", "-p", "rnkit-api", "--message-format=json"]
    output = subprocess.check_output(command, cwd=ROOT)
    for line in output.splitlines():
        entry = json.loads(line)
        if entry.get("reason") == "build-script-executed" and "rnkit-api" in entry["package_id"]:
            data = (Path(entry["out_dir"]) / "api.json").read_text(encoding="utf-8")
            check(json.loads(data) and str(ROOT) not in data, "Invalid catalog")
            write(ROOT / "tools/rnkit-api/api.json", data.rstrip() + "\n")
            return
    raise ValueError("Missing rnkit-api build script output")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    commands = cli.add_subparsers(dest="command", required=True)
    package = commands.add_parser("pack", help="Create checksummed .crate archives without publishing")
    package.add_argument("new_directory", type=Path)
    test = commands.add_parser("verify", help="Install an isolated CLI and app from .crate archives")
    test.add_argument("archives", type=Path)
    test.add_argument("new_directory", type=Path)
    test.add_argument("--target", choices=TARGETS, action="append", default=[])
    test.add_argument("--release", action="store_true")
    bundle = commands.add_parser("sdk", help="Bundle a verified CLI with its packaged SDK sources")
    bundle.add_argument("archives", type=Path)
    bundle.add_argument("cli", type=Path)
    bundle.add_argument("new_directory", type=Path)
    bundle.add_argument("--windows-x64", action="store_true", help="Bundle a Windows CLI on another host")
    compare = commands.add_parser("compare-sdks", help="Compare the sources in two or more host bundles")
    compare.add_argument("archives", type=Path, nargs="+")
    exercise = commands.add_parser("smoke", help="Test an unpacked SDK in a new project")
    exercise.add_argument("sdk", type=Path)
    exercise.add_argument("new_directory", type=Path)
    exercise.add_argument("--target", choices=TARGETS, action="append", default=[])
    exercise.add_argument("--all-examples", action="store_true", help="Create and check all three starters")
    exercise.add_argument("--ui", action="store_true", help="Run the release UI tests on one selected target")
    exercise.add_argument("--browser", choices=("chromium", "webkit", "firefox"))
    exercise.add_argument("--device", help="Simulator or Android emulator for UI tests")
    exercise.add_argument("--android-test-key", action="store_true", help="Test-sign a temporary APK copy")
    commands.add_parser("refresh-api", help="Update the packaged facade index from Rust sources")
    options = cli.parse_args()
    if options.command == "pack":
        pack(options.new_directory.resolve())
    elif options.command == "verify":
        verify(options.archives.resolve(), options.new_directory.resolve(), options.target, options.release)
    elif options.command == "sdk":
        sdk(options.archives.resolve(), options.cli.resolve(), options.new_directory.resolve(), options.windows_x64)
    elif options.command == "compare-sdks":
        print(json.dumps(compare_sdks(options.archives), indent=2))
    elif options.command == "smoke":
        smoke(options.sdk.resolve(), options.new_directory.resolve(), options.target,
              all_examples=options.all_examples, ui_args=driver_args(options))
    else:
        refresh()


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, tarfile.TarError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))

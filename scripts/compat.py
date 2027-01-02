#!/usr/bin/env python3
"""Check that an app of the last release still builds with this checkout.

    python3 scripts/compat.py prelude   names that the prelude gained
    python3 scripts/compat.py apps      build and test the examples of the last release
    python3 scripts/compat.py api       compare the public API of every package
    python3 scripts/compat.py starters  build and test each app that rnkit init makes
    python3 scripts/compat.py hosts     keep the host files of earlier releases (--write)

The last release is the newest one on crates.io. Its packages name the commit
they were made from, so nothing has to be kept up by hand. A release that
starts a new line, such as 0.4.0 after 0.3.2, may break an app: `prelude` and
`apps` then report what changed without failing. `api` reads the versions
itself.
"""
import argparse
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
import tomllib

import kit
from release import ROOT, SCENARIOS, check, line, read

FACADE = "crates/rust-native-kit/src/lib.rs"
# Generated from the SDKs of the platforms. They follow those, not the kit.
GENERATED = ("rnkit-apple-sdk", "rnkit-swift-sdk", "rnkit-android-sdk", "rnkit-android-libraries",
             "rnkit-windows-sdk", "rnkit-web-sdk")


def last_release():
    versions = kit.published("rust-native-kit")
    check(versions, "rust-native-kit is not on the registry")
    version = versions[-1]
    files = members(kit.fetch(kit.DOWNLOAD.format(name="rust-native-kit", version=version)))
    commit = json.loads(files[".cargo_vcs_info.json"])["git"]["sha1"]
    if subprocess.run(["git", "cat-file", "-e", f"{commit}^{{commit}}"], cwd=ROOT, capture_output=True).returncode:
        subprocess.run(["git", "fetch", "-q", "--depth=1", "origin", commit], cwd=ROOT, check=True)
    return version, commit


def members(data):
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        return {member.name.split("/", 1)[1]: tar.extractfile(member).read() for member in tar if member.isfile()}


def shown(commit, path):
    return subprocess.check_output(["git", "show", f"{commit}:{path}"], cwd=ROOT).decode()


def prelude_names(source):
    """Every name that `use rust_native::prelude::*` brings into an app."""
    source = re.sub(r"//[^\n]*", "", source)
    start = source.index("pub mod prelude {")
    depth, end = 0, start
    for end in range(source.index("{", start), len(source)):
        depth += {"{": 1, "}": -1}.get(source[end], 0)
        if not depth:
            break
    names = set()
    for item in re.findall(r"pub use ([^;]+);", source[start:end]):
        check("*" not in item, "Name each item of the prelude, so that this check sees it")
        listed = item[item.index("{") + 1:item.rindex("}")].split(",") if "{" in item else [item]
        names |= {re.split(r"::|\sas\s", name.strip())[-1].strip() for name in listed if name.strip()}
    return names


def prelude(_):
    version, commit = last_release()
    old, new = prelude_names(shown(commit, FACADE)), prelude_names((ROOT / FACADE).read_text())
    added, removed = sorted(new - old), sorted(old - new)
    print(f"Prelude since {version}: added {added or 'nothing'}, removed {removed or 'nothing'}")
    # 0.3.1 added `splash` and hid the module of that name in an app.
    return not (added or removed) or fresh_line(version)


def fresh_line(version):
    current = read(ROOT / "Cargo.toml")["workspace"]["package"]["version"]
    if line(current) == line(version):
        return False
    print(f"{current} starts a new line after {version}, so an app may have to change. Describe it in the changelog.")
    return True


def apps(options):
    version, commit = last_release()
    with tempfile.TemporaryDirectory(prefix="kit-compat-") as scratch:
        root = Path(scratch)
        archive = subprocess.check_output(["git", "archive", commit, "examples"], cwd=ROOT)
        with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
            tar.extractall(root, filter="data")
        for path in root.glob("examples/*/Cargo.toml"):
            # An example with a workspace of its own is not an app of this one.
            if "workspace" in read(path):
                shutil.rmtree(path.parent)
                continue
            # Some name a package of the kit by its place beside them.
            text = re.sub(r'path = "\.\./\.\./(?!examples/)', f'path = "{ROOT.as_posix()}/', path.read_text())
            path.write_text(text)
        write_workspace(root, tomllib.loads(shown(commit, "Cargo.toml")))
        for name in ("Cargo.lock", "rust-toolchain.toml"):
            shutil.copy(ROOT / name, root / name)
        target = os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target" / "compat"))
        names = [read(path)["package"]["name"] for path in sorted(root.glob("examples/*/Cargo.toml"))]
        print(f"Building {', '.join(names)} of {version} ({commit[:7]}) with this checkout", flush=True)
        packages = [part for name in names for part in ("-p", name)]
        command = ["cargo", "test" if options.target is None else "check", *packages, "--target-dir", target]
        if options.target:
            command += ["--target", options.target]
        if not subprocess.run(command, cwd=root).returncode:
            return True
    return fresh_line(version)


def write_workspace(root, old):
    """The workspace of the last release with the packages of this checkout."""
    now = read(ROOT / "Cargo.toml")["workspace"]
    dependencies = {}
    for name, entry in old["workspace"]["dependencies"].items():
        if isinstance(entry, dict) and "path" in entry:
            if name not in now["dependencies"]:
                # A package that was never released cannot be missed by an app.
                check(not kit.published(name), f"{name} is gone from this checkout")
                continue
            entry = {key: value for key, value in entry.items() if key != "version"}
            entry["path"] = (ROOT / now["dependencies"][name]["path"]).as_posix()
        dependencies[name] = entry
    members = [path.parent.relative_to(root).as_posix() for path in sorted(root.glob("examples/*/Cargo.toml"))]
    text = ['[workspace]', 'resolver = "3"', f'members = {toml(members)}', '[workspace.package]']
    text += [f"{key} = {toml(value)}" for key, value in old["workspace"]["package"].items()]
    text += ["[workspace.lints.rust]"]
    text += [f"{key} = {toml(value)}" for key, value in old["workspace"]["lints"]["rust"].items()]
    text += ["[workspace.dependencies]"]
    text += [f"{key} = {toml(value)}" for key, value in dependencies.items()]
    (root / "Cargo.toml").write_text("\n".join(text) + "\n")


def toml(value):
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{json.dumps(key)} = {toml(item)}" for key, item in value.items()) + " }"
    if isinstance(value, list):
        return "[" + ", ".join(map(toml, value)) + "]"
    return json.dumps(value)


def api(options):
    _, found = kit.packages()
    names = []
    for name, package in sorted(found.items()):
        library = any("lib" in target["kind"] for target in package["targets"])
        if library and name not in GENERATED and not package["manifest_path"].startswith(str(ROOT / "tools")) \
                and kit.published(name):
            names.append(name)
    chosen = names[options.part - 1::options.parts]
    print(f"Comparing {len(chosen)} of {len(names)} packages with crates.io", flush=True)
    return not subprocess.run(["cargo", "semver-checks", *(part for name in chosen for part in ("-p", name))],
                              cwd=ROOT).returncode


def starters(_):
    target = os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target" / "compat"))
    subprocess.run(["cargo", "build", "-q", "--locked", "-p", "rnkit", "--target-dir", target], cwd=ROOT, check=True)
    program = Path(target) / "debug" / ("rnkit.exe" if os.name == "nt" else "rnkit")
    failed = []
    with tempfile.TemporaryDirectory(prefix="kit-starters-") as scratch:
        for example in (None, *SCENARIOS):
            name = example or "app"
            app = Path(scratch) / name
            subprocess.run([program, "init", app, "--name", f"starter-{name}", "--kit-path", ROOT,
                            "--targets", "ios,android,macos,windows,web",
                            *(["--example", example] if example else [])], check=True)
            # The versions of the kit, so that nothing new on the registry decides the result.
            shutil.copy(ROOT / "Cargo.lock", app / "Cargo.lock")
            if subprocess.run(["cargo", "test", "-q", "--target-dir", target], cwd=app).returncode:
                failed.append(name)
    print(f"Starters that failed: {', '.join(failed) or 'none'}")
    return not failed


TEMPLATES = ROOT / "tools/rnkit-build/templates"


def hosts(options):
    """`rnkit upgrade` merges a change of a host template into the file of an
    app. It needs the template that the app started from."""
    wanted, last = {}, {}
    versions = kit.published("rnkit-build")
    for version in versions:
        files = members(kit.fetch(kit.DOWNLOAD.format(name="rnkit-build", version=version)))
        for path, data in sorted(files.items()):
            if path.startswith("templates/hosts/") and last.get(path) != data:
                wanted[f"{version}/{path.removeprefix('templates/hosts/')}"] = data
                last[path] = data
    # The newest text of a file that did not change since is the template itself.
    for name in list(wanted):
        version, path = name.split("/", 1)
        current = TEMPLATES / "hosts" / path
        if current.is_file() and current.read_bytes() == wanted[name]:
            del wanted[name]
    folder = TEMPLATES / "history"
    found = {file.relative_to(folder).as_posix(): file.read_bytes() for file in folder.rglob("*") if file.is_file()}
    if found == wanted:
        print(f"The history of the hosts has all {len(wanted)} earlier files")
        return True
    if options.write:
        shutil.rmtree(folder, ignore_errors=True)
        for name, data in wanted.items():
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_bytes(data)
        listed = "".join(f'    "{name}",\n' for name in sorted(wanted))
        (TEMPLATES.parent / "src/hosts/history.rs").write_text(
            "// Written by scripts/compat.py hosts --write.\nhistory![\n" + listed + "]\n")
        print(f"Wrote {len(wanted)} earlier host files")
        return True
    print("The history of the hosts is not complete. Run python3 scripts/compat.py hosts --write:")
    print("\n".join(sorted(set(found) ^ set(wanted))) or "a file has another text")
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("prelude").set_defaults(run=prelude)
    command = commands.add_parser("apps")
    command.add_argument("--target", help="check for this Rust target instead of running the tests")
    command.set_defaults(run=apps)
    commands.add_parser("starters").set_defaults(run=starters)
    command = commands.add_parser("api")
    command.add_argument("--part", type=int, default=1)
    command.add_argument("--parts", type=int, default=1, help="split the packages, for machines side by side")
    command.set_defaults(run=api)
    command = commands.add_parser("hosts")
    command.add_argument("--write", action="store_true")
    command.set_defaults(run=hosts)
    options = parser.parse_args()
    sys.exit(0 if options.run(options) else 1)


if __name__ == "__main__":
    main()

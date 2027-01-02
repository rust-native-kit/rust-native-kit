#!/usr/bin/env python3
"""Build the finished Studio of this computer as one file for a release.

    python3 scripts/studio.py FOLDER

`rnkit studio` downloads that file (tools/rnkit/src/game/app.rs). The names and
what is inside have to stay the same in both places.
"""
import hashlib
import os
import pathlib
import platform
import subprocess
import sys
import tarfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    system = {"Darwin": "macos", "Windows": "windows"}[platform.system()]
    arch = {"arm64": "aarch64", "ARM64": "aarch64", "x86_64": "x86_64", "AMD64": "x86_64"}[platform.machine()]
    # Rust links Intel programs for 10.12 by itself, where Swift is no part of the
    # system, and the program does not start.
    oldest = {"MACOSX_DEPLOYMENT_TARGET": "10.15"} if (system, arch) == ("macos", "x86_64") else {}
    build = subprocess.run(
        ["cargo", "run", "--locked", "--profile", "play", "-p", "rnkit-studio", "--", "--build-host"],
        cwd=ROOT, env=os.environ | oldest, stdout=subprocess.PIPE, text=True, encoding="utf-8", check=True)
    made = pathlib.Path(build.stdout.strip().splitlines()[-1])
    # The app on a Mac. On Windows everything beside the program.
    if system == "macos":
        source, top = made, "RNKit Studio.app"
        subprocess.run(["codesign", "--verify", "--strict", made], check=True)
    else:
        source, top = made.parent, "RNKit Studio"
    if not source.is_dir():
        sys.exit(f"Studio is missing at {source}")
    name = f"rnkit-studio-{version}-{system}-{arch}.tar.gz"
    with tarfile.open(out / name, "w:gz") as file:
        file.add(source, top, filter=lambda f: None if f.name.endswith(".pdb") else f)
    digest = hashlib.sha256((out / name).read_bytes()).hexdigest()
    (out / f"{name}.sha256").write_text(f"{digest}  {name}\n")
    print(f"{out / name} ({(out / name).stat().st_size / 1e6:.0f} MB)")


main()

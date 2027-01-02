#!/usr/bin/env python3
"""Build the finished Studio and tools of this computer for a release.

    python3 scripts/studio.py FOLDER

`rnkit studio` and `rnkit game` download these files (tools/rnkit/src/game/app.rs).
The names and what is inside have to stay the same in both places.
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
TOOLS = ["rnkit-game-build", "rnkit-game-profiler"]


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
    pack(out, f"rnkit-studio-{version}-{system}-{arch}.tar.gz", [(source, top)])

    subprocess.run(["cargo", "build", "--locked", "--release", *(part for name in TOOLS for part in ("-p", name))],
                   cwd=ROOT, env=os.environ | oldest, check=True)
    folder = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release"
    suffix = ".exe" if system == "windows" else ""
    pack(out, f"rnkit-tools-{version}-{system}-{arch}.tar.gz",
         [(folder / f"{name}{suffix}", f"bin/{name}{suffix}") for name in TOOLS])


def pack(out, name, files):
    with tarfile.open(out / name, "w:gz") as file:
        for source, inside in files:
            file.add(source, inside, filter=lambda f: None if f.name.endswith(".pdb") else f)
    digest = hashlib.sha256((out / name).read_bytes()).hexdigest()
    (out / f"{name}.sha256").write_text(f"{digest}  {name}\n")
    print(f"{out / name} ({(out / name).stat().st_size / 1e6:.0f} MB)")


main()

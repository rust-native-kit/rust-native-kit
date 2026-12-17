"""Build selected Swift SDKs and check every Rust import in the real archive."""

import argparse
from collections import Counter
import filecmp
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "platforms/apple/rnkit-swift-sdk"
TARGETS = {
    "macos": ("macosx", "aarch64-apple-darwin"),
    "ios": ("iphoneos", "aarch64-apple-ios"),
    "ios-sim": ("iphonesimulator", "aarch64-apple-ios-sim"),
}


def output(*command):
    return subprocess.check_output(command, cwd=ROOT, text=True).strip()


def regenerate(directory, graphs):
    runner = ["cargo", "run", "--release", "--locked", "-p", "rnkit-codegen", "--", "apple"]
    tables = []
    for os_name, (sdk, _) in TARGETS.items():
        path = output("xcrun", "--sdk", sdk, "--show-sdk-path")
        table = directory / (os_name + ".tsv")
        options = ["--graphs", graphs / os_name] if graphs else []
        subprocess.run([*runner, "swift-index", os_name, path, table, *options],
                       cwd=ROOT, check=True)
        tables.append(table)
    generated = directory / "crate"
    subprocess.run([*runner, "swift-bind", *tables, generated, "--modules", "all",
                    "--except", PACKAGE / "exceptions.tsv"], cwd=ROOT, check=True)
    files = ("Cargo.toml", "api-macos.tsv", "api-ios.tsv", "simulator.tsv", "exceptions.tsv")
    changed = [name for name in files
               if not filecmp.cmp(generated / name, PACKAGE / name, shallow=False)]
    if changed:
        raise SystemExit("generated files differ: " + ", ".join(changed))
    print("Swift SDK tables and feature list match", flush=True)


def check_directory(directory):
    imports = Counter(re.findall(
        r"\bfn (rnkit_sw_[0-9a-f]{16})\(", (directory / "bindings.rs").read_text()
    ))
    if not imports or any(n != 1 for n in imports.values()):
        raise SystemExit("expected one Rust declaration per generated entry")
    names = output("xcrun", "nm", "-gjU", directory / "librnkit_swift_sdk.a")
    exported = Counter(name[1:] for name in names.splitlines() if name.startswith("_rnkit_sw_"))
    if exported != imports:
        missing, extra = imports - exported, exported - imports
        raise SystemExit(
            f"Rust/Swift mismatch, {len(missing)} missing {list(missing)[:4]}, "
            f"{len(extra)} unexpected {list(extra)[:4]}"
        )
    if names.splitlines().count("_rnkit_swift_value_release") != 1:
        raise SystemExit("expected exactly one Swift release function")
    return len(imports)


def check(os_name, release):
    _, target = TARGETS[os_name]
    profile = ["--release"] if release else []
    messages = output("cargo", "build", "--locked", "-p", "rnkit-swift-sdk", "--features",
                      "all", "--target", target, "--message-format", "json-render-diagnostics",
                      *profile)
    paths = [
        Path(m["out_dir"]) for m in map(json.loads, messages.splitlines())
        if m["reason"] == "build-script-executed" and "rnkit-swift-sdk" in m["package_id"]
    ]
    if len(paths) != 1:
        raise SystemExit(f"{target}: could not identify the build output")
    count = check_directory(paths[0])
    print(f"{target}: {count:,} Rust imports match Swift exports", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS, action="append",
                        help="repeat to build a subset, default all three arm64 targets")
    parser.add_argument("--release", action="store_true")
    parser.add_argument("--regenerate", action="store_true",
                        help="extract the installed SDKs and compare the pinned files first")
    parser.add_argument("--graphs", type=Path,
                        help="use cached symbol graphs in {macos,ios,ios-sim}/<Module>/")
    parser.add_argument("--tables-only", action="store_true", help="regenerate without building")
    args = parser.parse_args()
    os.environ.setdefault("IPHONEOS_DEPLOYMENT_TARGET", "13.0")
    if args.regenerate or args.tables_only or args.graphs:
        with tempfile.TemporaryDirectory(prefix="rnkit-swift-") as tmp:
            regenerate(Path(tmp), args.graphs.resolve() if args.graphs else None)
    if not args.tables_only:
        for name in args.target or TARGETS:
            check(name, args.release)


if __name__ == "__main__":
    main()

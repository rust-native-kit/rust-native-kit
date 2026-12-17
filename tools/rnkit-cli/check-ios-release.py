"""Validate an iOS starter's release executable and separate crash symbols."""

import argparse
from pathlib import Path
import plistlib
import re
import subprocess


def uuids(path):
    output = subprocess.check_output(["xcrun", "dwarfdump", "--uuid", path], text=True)
    result = set(re.findall(r"^UUID: ([0-9a-fA-F-]{36}) \(([^)]+)\)", output, re.MULTILINE))
    if not result:
        raise ValueError(f"{path} has no Mach-O UUID")
    return result


def check(app):
    info = plistlib.loads((app / "Info.plist").read_bytes())
    binary = app / info["CFBundleExecutable"]
    symbols = app.with_suffix(".app.dSYM")
    if not symbols.is_dir() or list(app.rglob("*.dSYM")):
        raise ValueError("Keep the dSYM alongside the app and outside the bundle")
    if uuids(binary) != uuids(symbols):
        raise ValueError("dSYM UUIDs or architectures do not match the executable")
    table = subprocess.check_output(["xcrun", "nm", "-ap", binary])
    if re.search(rb"\sOSO\s", table):
        raise ValueError("Release executable contains debug map entries with build paths")
    data = binary.read_bytes()
    for path in (Path.home(), app.absolute().parent, app.resolve().parent):
        if path != path.parent and (str(path) + "/").encode() in data:
            raise ValueError("Release executable contains a local path")
    print(f"{info['DTPlatformName']} release executable verified with matching dSYM")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path, nargs="+")
    for bundle in parser.parse_args().app:
        check(bundle)

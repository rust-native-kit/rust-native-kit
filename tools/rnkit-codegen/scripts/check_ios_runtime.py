"""Check generated APIs on a booted simulator, including older runtimes."""

import argparse
import json
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
FRAMEWORKS = Path("System/Library/Frameworks")


def output(*args):
    try:
        return subprocess.check_output(args, cwd=ROOT, text=True).strip()
    except subprocess.CalledProcessError as error:
        raise SystemExit(error.returncode) from None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("device", help="UDID of a booted iOS simulator")
    parser.add_argument(
        "--test", choices=("runtime", "pencilkit", "sdk", "drawing", "values"), default="runtime",
        help="compare declarations with the runtime, exercise PKCanvasView or call SDK samples",
    )
    args = parser.parse_args()
    arch = platform.machine()
    targets = {"arm64": "aarch64-apple-ios-sim", "x86_64": "x86_64-apple-ios"}
    if arch not in targets:
        parser.error("unsupported host architecture")
    if args.test == "pencilkit":
        run(args.device, targets[arch], "rnkit-ios", "pencilkit")
    elif args.test == "values":
        run(args.device, targets[arch], "rnkit-swift-sdk", "values",
            features=("--features", "Swift,Foundation,CryptoKit"), options=("--nocapture",))
    elif args.test == "drawing":
        run(args.device, targets[arch], "rnkit-swift-sdk", "drawing",
            features=("--features", "PencilKit"))
    elif args.test == "sdk":
        run(args.device, targets[arch], "rnkit-apple", "sdk", options=("--nocapture",))
    else:
        features = supported_features(parser, args.device)
        run(args.device, targets[arch], "rnkit-apple-sdk", "runtime-ios",
            features=("--features", features), options=("--ignored", "--nocapture"))


def supported_features(parser, device):
    sdk = Path(output("xcrun", "--sdk", "iphonesimulator", "--show-sdk-path"))
    runtime = Path(output("xcrun", "simctl", "getenv", device, "SIMULATOR_ROOT"))
    if not (sdk / FRAMEWORKS).is_dir() or not (runtime / FRAMEWORKS).is_dir():
        parser.error("missing simulator SDK or runtime framework directory")

    metadata = json.loads(output("cargo", "metadata", "--format-version=1", "--no-deps", "--locked"))
    package = next(p for p in metadata["packages"] if p["name"] == "rnkit-apple-sdk")
    features = package["features"]["all"]
    # Some features are support modules, or already disabled on the simulator.
    # Only filter frameworks present in the simulator SDK but absent on this OS.
    missing = []
    for name in features:
        path = FRAMEWORKS / (name + ".framework")
        if (sdk / path).is_dir() and not (runtime / path).is_dir():
            missing.append(name)
    selected = ",".join(f for f in features if f not in missing) if missing else "all"
    print("Frameworks absent on this runtime:", ", ".join(missing) or "none", flush=True)
    return selected


def run(device, target, package, test_name, features=(), options=()):
    messages = output(
        "cargo", "test", "--locked", "--no-run", "--message-format=json-render-diagnostics",
        "-p", package, *features, "--target", target, "--test", test_name,
    )
    binaries = [
        msg["executable"] for msg in map(json.loads, messages.splitlines())
        if msg.get("reason") == "compiler-artifact" and msg.get("executable")
        and msg["target"]["name"] == test_name
    ]
    if len(binaries) != 1:
        raise SystemExit(f"could not identify the {test_name} executable")
    executable = Path(binaries[0])
    if test_name not in ("pencilkit", "drawing"):
        spawn(device, executable, options)
        return

    # PKDrawing persists a replica identifier using the main bundle ID.
    # A bare Cargo binary has no ID and can trap in CoreFoundation on iOS 26.
    # Give the test its own bundle without installing an app on the simulator.
    with tempfile.TemporaryDirectory(prefix="rnkit-pencilkit-") as directory:
        app = Path(directory) / "PencilKitTests.app"
        app.mkdir()
        info = {
            "CFBundleIdentifier": f"dev.rnkit.tests.{test_name}",
            "CFBundleName": "PencilKitTests",
            "CFBundleExecutable": "PencilKitTests",
            "CFBundlePackageType": "APPL",
            "CFBundleVersion": "1",
            "CFBundleShortVersionString": "1.0",
        }
        (app / "Info.plist").write_bytes(plistlib.dumps(info))
        bundled = app / info["CFBundleExecutable"]
        shutil.copy2(executable, bundled)
        spawn(device, bundled, options)


def spawn(device, executable, options):
    result = subprocess.run(
        ["xcrun", "simctl", "spawn", device, executable, *options],
        cwd=ROOT, timeout=180,
    )
    if result.returncode:
        raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()

"""Collect release input trials from one device, rotating the launch order."""

import argparse
import itertools
import json
import secrets
import subprocess
import time
from pathlib import Path

from report import validate

BASE = Path(__file__).resolve().parent
MODES = ("native", "rnkit", "fabric")
PACKAGE = "dev.rnkit.benchmark"
IOS_ID = PACKAGE + ".InputComparison"


def output(*command):
    return subprocess.check_output(command, text=True, timeout=60).strip()


def android(serial, mode, feedback):
    adb = ("adb", "-s", serial)
    token = secrets.token_hex(10)
    result = output(*adb, "shell", "am", "start", "-S", "-W", "-n", PACKAGE + "/.Trial",
                    "--es", "mode", mode, "--es", "feedback", feedback, "--es", "token", token)
    if "Status: ok" not in result:
        raise RuntimeError(result)
    end = time.monotonic() + 47
    path = f"/sdcard/Android/data/{PACKAGE}/files/input.json"
    while time.monotonic() < end:
        time.sleep(1)
        data = output(*adb, "exec-out", "cat", path)
        if data.startswith("{"):
            record = json.loads(data)
            if record.get("token") == token:
                if record["feedback"] != feedback:
                    raise ValueError("Feedback did not match")
                record.pop("token")
                return record
        if not output(*adb, "shell", "pidof", PACKAGE, "||", "true"):
            break
    raise RuntimeError(f"Android {mode} produced no fresh trial. See adb logcat for RNKitTrial and AndroidRuntime.")


def ios(udid, mode, log):
    method = {"native": "Native", "rnkit": "Kit", "fabric": "Fabric"}[mode]
    after = time.time_ns()
    command = [
        "xcodebuild", "-workspace", "InputComparison.xcworkspace",
        "-scheme", "InputComparison", "-configuration", "Release",
        "-destination", f"platform=iOS Simulator,id={udid}",
        "-derivedDataPath", "build/derived", "ONLY_ACTIVE_ARCH=YES", "ARCHS=arm64",
        "test-without-building", f"-only-testing:Taps/Taps/test{method}",
    ]
    with log.open("w") as stream:
        subprocess.run(command, cwd=BASE / "ios", stdout=stream, stderr=subprocess.STDOUT,
                       timeout=400, check=True)
    directory = output("xcrun", "simctl", "get_app_container", udid, IOS_ID, "data")
    path = Path(directory) / "Library" / "Caches" / f"input-{mode}.json"
    if path.stat().st_mtime_ns < after:
        raise ValueError("Stale iOS record")
    return json.loads(path.read_text())


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("android", "ios"))
    parser.add_argument("device", help="adb serial or booted simulator UDID")
    parser.add_argument("output", type=Path, help="New directory for raw samples")
    parser.add_argument("--rounds", type=int, default=6)
    parser.add_argument("--feedback", choices=("both", "flat", "ripple", "steady"), default="both")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    if args.platform == "ios" and args.feedback != "both":
        parser.error("The feedback switch only applies to Android")
    args.output.mkdir(parents=True)
    if args.platform == "android":
        apk = BASE / "android/build/outputs/apk/release/InputComparison-release.apk"
        adb = ("adb", "-s", args.device)
        if "Success" not in output(*adb, "install", "-r", apk):
            raise RuntimeError("Could not install the locally signed release app")
        info = output(*adb, "shell", "dumpsys", "SurfaceFlinger")
        renderer = next((s.strip() for s in info.splitlines() if "GLES:" in s), "unknown")
        variants = ("flat", "ripple") if args.feedback == "both" else (args.feedback,)
    else:
        variants = ("system",)
    # Record the plan before launching so interrupted sessions cannot be
    # mistaken for smaller complete experiments.
    plan = {"platform": args.platform, "rounds": args.rounds, "variants": variants}
    (args.output / "session.json").write_text(json.dumps(plan) + "\n")
    # All six permutations ensure each app has each position exactly twice.
    orders = list(itertools.permutations(MODES))
    for index in range(args.rounds):
        for variant in (variants if index % 2 == 0 else variants[::-1]):
            for mode in orders[index % len(orders)]:
                stem = args.output / f"{index+1:02d}-{variant}-{mode}"
                print(f"Starting {stem.name}", flush=True)
                if args.platform == "android":
                    record = android(args.device, mode, variant)
                    record["renderer"] = renderer
                else:
                    record = ios(args.device, mode, stem.with_suffix(".log"))
                    record["feedback"] = variant
                if record["mode"] != mode or record["platform"] != args.platform:
                    raise ValueError("Unexpected mode or platform")
                record["round"] = index + 1
                validate(record)
                stem.with_suffix(".json").write_text(json.dumps(record, separators=(",", ":")) + "\n")
    print(f"Complete. Run python3 {BASE/'report.py'} {args.output}")


if __name__ == "__main__":
    run()

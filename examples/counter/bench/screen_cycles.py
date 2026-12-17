"""Repeat 100,000-row photo screen entry and removal in one process on Apple or Android hosts."""
import argparse
import json
import math
from pathlib import Path
from statistics import median
import subprocess
import secrets
import time

BUNDLE = "dev.rust-native-kit.trial"
APP = Path("target/bench/Trial.app")
ENGINES = ("native", "rnkit")


def android(device, engine, stem):
    package = "dev.rnkit.counter.debug"
    token = secrets.token_hex(10)
    adb = ["adb", "-s", device]
    args = ["shell", "am", "start", "-W", "-S", "-n", package + "/dev.rnkit.PhotoTrialActivity",
            "--es", "engine", engine, "--es", "cycles", token]
    message = subprocess.check_output(adb + args, timeout=45, text=True)
    if "Status: ok" not in message:
        raise RuntimeError(message)
    until = time.monotonic() + 125
    while time.monotonic() < until:
        time.sleep(2)
        response = subprocess.run(adb + ["exec-out", "run-as", package, "cat", "files/cycles.json"],
                                  capture_output=True, timeout=10, text=True)
        if response.stdout.startswith("{"):
            current = json.loads(response.stdout)
            if current.get("token") == token and current["engine"] == engine:
                current.pop("token")
                stem.with_suffix(".json").write_text(json.dumps(current) + "\n")
                return current
        if not subprocess.check_output(adb + ["shell", "pidof", package, "||", "true"],
                                       text=True, timeout=10).strip():
            break
    raise RuntimeError("No result from the Android activity. Check the fixture and adb logcat.")


def run(device, engine, stem, flags=()):
    if device == "mac":
        command = ["target/bench/trial"]
    else:
        command = ["xcrun", "simctl", "launch", "--console", "--terminate-running-process", device, BUNDLE]
    log = stem.with_suffix(".log")
    with log.open("w") as stream:
        subprocess.run(command + [engine, "cycles", *flags], stdout=stream, stderr=subprocess.STDOUT,
                       check=True, timeout=1100 if "stress" in flags else 600 if "long" in flags else 170)
    lines = log.read_text().splitlines()
    if "pressure" in flags and engine == "rnkit" and not any(
            line.startswith("PRESSURE ") and line.endswith("visible true") for line in lines):
        raise ValueError("Memory warning was not observed")
    records = [json.loads(line[7:]) for line in lines if line.startswith("CYCLES ")]
    if len(records) != 1 or records[0]["engine"] != engine:
        raise ValueError("Check " + str(log))
    stem.with_suffix(".json").write_text(json.dumps(records[0]) + "\n")
    return records[0]


def measurements(record, count=36):
    data = record["samples"]
    if record["warmup"] != 6 or len(data) != count:
        raise ValueError("Incomplete lifecycle run")
    footprint, opened = (("pssMiB", "openPssMiB") if "pssMiB" in data[0]
                         else ("footprintMiB", "openFootprintMiB"))
    for i, sample in enumerate(data):
        if sample["index"] != i or sample["early"] is not (i % 3 == 0):
            raise ValueError("Unbalanced early/loaded sequence")
        for key in ("openMs", "closeMs", opened, footprint, "rssMiB"):
            if not math.isfinite(sample[key]) or sample[key] < 0:
                raise ValueError("Invalid " + key)
        for key in ("root", "collection", "feed"):
            if type(sample[key]) is not bool:
                raise ValueError("Missing weak reference result")
    result = {"retained": {key: [i for i, s in enumerate(data) if s[key]]
                           for key in ("root", "collection", "feed")}}
    if "cacheEnabled" in record:
        budget = 32 * 1024 * 1024 if record["cacheEnabled"] else 0
        for sample in data:
            if not (0 <= sample["cacheBytes"] <= budget and 0 <= sample["entries"] <= 256):
                raise ValueError("Image cache violated its budget")
        result["cache"] = {
            "enabled": record["cacheEnabled"],
            "peakBytes": max(s["cacheBytes"] for s in data),
            "peakEntries": max(s["entries"] for s in data),
            "afterClearMiB": record["afterClearMiB"],
        }
    samples = data[record["warmup"]:]
    for field in (footprint, "rssMiB"):
        values = [s[field] for s in samples]
        # Six entries per window gives both windows four loaded and two cancelled entries.
        before, after = median(values[:6]), median(values[-6:])
        result[field] = dict(first=before, last=after, delta=after-before, high=max(values))
    for early in (False, True):
        subset = [s for s in samples if s["early"] == early]
        result["early" if early else "loaded"] = {
            name: median(s[name] for s in subset) for name in ("openMs", "closeMs", opened)
        }
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("device", help="mac, a booted simulator UDID or an Android serial with --android")
    parser.add_argument("output", type=Path, help="New directory for recordings")
    parser.add_argument("--pairs", type=int, default=2)
    parser.add_argument("--android", action="store_true", help="Use an Android debug Counter with adb reverse set")
    length = parser.add_mutually_exclusive_group()
    length.add_argument("--long", action="store_true", help="180 measured cycles on Apple targets")
    length.add_argument("--stress", action="store_true", help="420 measured cycles past the 256-image cache limit")
    parser.add_argument("--no-cache", action="store_true", help="Disable decoded thumbnail reuse on Apple targets")
    parser.add_argument("--inspect", action="store_true", help="Pause for 30 seconds with all screens closed on Mac")
    parser.add_argument("--pressure", action="store_true", help="Post an iOS memory warning with active image views")
    args = parser.parse_args()
    if args.inspect and args.device != "mac":
        parser.error("--inspect needs mac")
    if args.pressure and (args.device == "mac" or args.no_cache):
        parser.error("--pressure needs an iOS simulator with cache enabled")
    flags = [name for name in ("long", "stress", "no-cache", "inspect", "pressure")
             if getattr(args, name.replace("-", "_"))]
    if args.android and flags:
        parser.error("The Android activity has a fixed 36-cycle workload. Use memory_warning.py for trim.")
    if args.device == "mac":
        flags.append("background")
    if args.pairs < 1:
        parser.error("--pairs must be positive")
    args.output.mkdir(parents=True)
    if args.device != "mac" and not args.android:
        subprocess.run(["xcrun", "simctl", "install", args.device, APP], check=True)
    unit = "pssMiB" if args.android else "footprintMiB"
    records = []
    failed = False
    for i in range(args.pairs):
        for engine in ENGINES if i % 2 == 0 else ENGINES[::-1]:
            name = f"{i+1:02d}-{engine}"
            print("Starting", name, flush=True)
            stem = args.output / name
            recording = (android(args.device, engine, stem) if args.android
                         else run(args.device, engine, stem, flags))
            measure = measurements(recording, 426 if args.stress else 186 if args.long else 36)
            records.append({"pair": i+1, "engine": engine, **measure})
            leaked = {k: v for k, v in measure["retained"].items() if v}
            failed |= bool(leaked)
            print(name, unit, "change %.2f" % measure[unit]["delta"],
                  "still retained", leaked, flush=True)
    (args.output / "summary.json").write_text(json.dumps(records, indent=2, allow_nan=False) + "\n")
    if failed:
        raise SystemExit("Some screens or lists were still retained. Inspect the recording.")


if __name__ == "__main__":
    main()

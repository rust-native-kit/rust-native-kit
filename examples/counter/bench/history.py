#!/usr/bin/env python3
"""Compare a moving history in paired RNKit and direct host launches."""

import argparse
import json
import math
from pathlib import Path
import secrets
from statistics import median
import subprocess
import time


ROOT = Path(__file__).resolve().parents[3]
BUILT = ROOT / "target/bench"
MODES = ("native", "rnkit")
N = 192
PERIOD = 8
TRIAL = "dev.rust-native-kit.trial"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def command(*args):
    try:
        return subprocess.check_output(args, text=True, timeout=60, stderr=subprocess.STDOUT).strip()
    except subprocess.CalledProcessError as err:
        raise RuntimeError(err.output[-2400:]) from err


def android(device, mode):
    adb = ("adb", "-s", device)
    package = "dev.rnkit.benchmark"
    token = secrets.token_hex(10)
    launch = command(*adb, "shell", "am", "start", "-W", "-S", "-n", package + "/.History",
                     "--es", "token", token, "--es", "mode", mode)
    require("Status: ok" in launch, launch)
    path = f"/sdcard/Android/data/{package}/files/history.json"
    deadline = time.monotonic() + 40
    while time.monotonic() < deadline:
        time.sleep(1)
        raw = command(*adb, "exec-out", "cat", path)
        if raw.startswith("{"):
            result = json.loads(raw)
            if result.pop("token", None) == token:
                return result
    raise RuntimeError("No fresh history report. Check RNKitHistory and AndroidRuntime in logcat.")


def apple(platform, device, mode):
    if platform == "macos":
        line = command(BUILT / "trial", mode, "history", "background")
    else:
        line = command("xcrun", "simctl", "launch", "--console", "--terminate-running-process",
                       device, TRIAL, mode, "history")
    reports = [json.loads(s[6:]) for s in line.splitlines() if s.startswith("TRIAL ")]
    require(len(reports) == 1, "Expected exactly one Apple history result")
    return reports[0]


def validate_desktop(r):
    require(r["verified"] == N + 32, "Incomplete observations")
    require(r["width"] == 300 and r["row"] == 48 and r["height"] == 192, "Unexpected viewport")
    require(len(r["readyNs"]) == N and all(v >= 0 for v in r["readyNs"]), "Missing layout time")
    if r["platform"] == "windows":
        require(r["workingSetKB"] > 0 and r["cpuMs"] >= 0 and r["scale"] > 0, "Invalid WinUI counters")
        require(len(r["motionNs"]) == len(r["draws"]) == N, "Incomplete WinUI timings")
        for i, (a, b, n) in enumerate(zip(r["motionNs"], r["readyNs"], r["draws"])):
            page = i % PERIOD == 0
            require(0 < a <= b and (a < b if page else a == b), "Unexpected WinUI motion time")
            require(n >= (2 if page else 1), "Missing WinUI rendering events")
    else:
        require(r["browser"] in ("chromium", "webkit", "firefox") and r["version"], "Unknown browser")
        require(5 <= r["peak"] <= 9, "Unexpected DOM window")
        # WebKit may expose a millisecond-resolution clock. Zero is then
        # below the timer resolution, including on plain scrolls.
        require(len(r["updateNs"]) == N and all(0 <= a <= b for a, b in zip(r["updateNs"], r["readyNs"])),
                "Invalid DOM timing")


def desktop_metrics(rows, result):
    if rows[0]["platform"] == "windows":
        result["medianWorkingSetKB"] = median(r["workingSetKB"] for r in rows)
        result["medianCpuMs"] = round(median(r["cpuMs"] for r in rows), 2)
        result["motion"] = percentiles(t for r in rows for t in r["motionNs"])
        for page, label in ((True, "Page"), (False, "Scroll")):
            draws = [n for r in rows for i, n in enumerate(r["draws"]) if (i % PERIOD == 0) == page]
            result["renderEvents" + label] = {"median": median(draws), "max": max(draws)}
    else:
        result["peakItems"] = max(r["peak"] for r in rows)
        result["belowTimerResolution"] = sum(v == 0 for r in rows for v in r["readyNs"])


def validate(r):
    require(r["mode"] in MODES and r["platform"] in (
        "macos", "ios", "android", "windows", "web"), "Unexpected variant")
    require((r["warmup"], r["page"], r["every"], r["count"]) == (32, 100, PERIOD, 102_800),
            "Incomplete prepend workload")
    ticks = [*r["tickNs"], r["elapsedNs"]]
    require(len(ticks) == N + 1 and ticks[0] == 0 and all(a < b for a, b in zip(ticks, ticks[1:])),
            "Invalid observation timestamps")
    if r["platform"] in ("windows", "web"):
        return validate_desktop(r)
    require(r["row"] > 0 and r["width"] > 0 and abs(r["height"] - 4 * r["row"]) <= 2,
            "Unexpected viewport")
    require(r["hz"] > 0 and r["elapsedNs"] > 0 and r["cpuMs"] >= 0, "Invalid clocks")
    require(r["bindingErrors"] == 0, f"Wrong message on screen. {r.get('firstMismatches', [])[:2]}")
    require(r["warmMaxError"] == 0, "Warmup shifted the reading position")
    for name in ["updateNs", "readyNs", "errors"]:
        require(len(r[name]) == N, f"Missing {name} observations")
    require(all(e == 0 for e in r["errors"]), "Message moved in its viewport")
    require(all(0 < a <= b for a, b in zip(r["updateNs"], r["readyNs"])), "Invalid update time")
    require(len(r["settled"]) == N and all(e == 0 for e in r["settled"]),
            "Reading position changed before the next tick")
    if r["platform"] == "android":
        require(r["pageBytes"] > 0, "Missing device page size")
        frames = r["frames"]
        require(frames and len(frames[0]) in (6, 12) and
                all(len(f) == len(frames[0]) and 0 <= f[0] < r["elapsedNs"]
                               and f[1] >= 0 and f[5] >= 0 for f in frames), "Invalid frame metrics")
        require(len(set(f[0] for f in frames)) == len(frames), "Repeated frame timestamps")


def percentiles(ns):
    values = sorted(v / 1e6 for v in ns)
    return {"n": len(values), "medianMs": round(median(values), 4),
            **{f"p{p}Ms": round(values[math.ceil(len(values) * p / 100) - 1], 4) for p in (95, 99)}}


def metrics(rows):
    frames = [(tick, stop) for r in rows
              for tick, stop in zip(r["tickNs"], r["tickNs"][1:] + [r["elapsedNs"]])]
    android_app = rows[0]["platform"] == "android"
    memory = "pssKB" if android_app else "residentKB"
    result = {
        "launches": len(rows), "observations": len(frames), "prepends": len(frames) // PERIOD,
        "cadence": percentiles(stop - tick for tick, stop in frames),
    }
    if rows[0]["platform"] in ("windows", "web"):
        desktop_metrics(rows, result)
    else:
        threshold = 1.5e9 / rows[0]["hz"]
        result.update({
            "changesOfAnchor": sum(e != 0 for r in rows for e in r["errors"]),
            "bindingErrors": sum(r["bindingErrors"] for r in rows),
            "medianCpuMs": round(median(r["cpuMs"] for r in rows), 2),
            f"median{memory[0].upper()}{memory[1:]}": median(r[memory] for r in rows),
            "longIntervals": sum(stop - tick > threshold for tick, stop in frames),
        })
    for name in ("updateNs", "readyNs"):
        if name == "updateNs" and rows[0]["platform"] == "windows":
            continue
        for flag, suffix in ((True, "Page"), (False, "Scroll")):
            result[name[:-2] + suffix] = percentiles(
                v for r in rows for i, v in enumerate(r[name]) if (i % PERIOD == 0) == flag)
    if android_app:
        samples = [f for r in rows for f in r["frames"]]
        deadlines = [f for f in samples if f[2] > 0 and f[1] > 0]
        require(deadlines, "No valid frame deadlines")
        missed = sum(f[1] > f[2] for f in deadlines)
        result["androidFrames"] = {
            "reported": len(samples), "validDeadlines": len(deadlines), "exceeded": missed,
            "exceededPercent": round(100 * missed / len(deadlines), 3),
            "droppedByListener": sum(f[5] for f in samples),
            "withoutMatchingTimestamp": sum(len(set(r["tickNs"]) - {f[0] for f in r["frames"]})
                                             for r in rows),
            "render": percentiles(f[1] for f in deadlines),
            "budget": percentiles(f[2] for f in deadlines),
        }
        # Keep the original six-column samples readable. Durations from
        # different parts of the pipeline can overlap, so do not sum them.
        parts = {"layout": 3, "draw": 4}
        if len(samples[0]) == 12:
            parts.update(gpu=6, commands=7, sync=8, swap=9, unknownDelay=10)
        for name, index in parts.items():
            values = [f[index] for f in samples if f[index] >= 0]
            if values:
                result["androidFrames"][name] = percentiles(values)
    return result


def summarize(records):
    require(len(records) >= 2 and len(records) % 2 == 0, "Incomplete pairs")
    for i, r in enumerate(records):
        validate(r)
        require(r["mode"] == MODES[(i % 2) ^ ((i // 2) % 2)], "Unexpected order")
        if r["platform"] == "android" and records[0]["platform"] == "android":
            require(len(r["frames"][0]) == len(records[0]["frames"][0]), "Different frame observers")
        for key in ("platform", "model", "sdk", "pageBytes", "hz", "row", "width", "height",
                    "browser", "version", "scale"):
            require(r.get(key) == records[0].get(key), f"Workload changed at {key}")
    by_mode = {mode: metrics([r for r in records if r["mode"] == mode]) for mode in MODES}
    gap = by_mode["rnkit"]["readyPage"]["p95Ms"] - by_mode["native"]["readyPage"]["p95Ms"]
    result = {key: records[0][key] for key in ("platform", "browser", "version", "scale", "hz")
              if key in records[0]}
    result.update({"order": [r["mode"] for r in records], "variants": by_mode,
                   "pageReadyP95DifferenceMs": round(gap, 4)})
    if records[0]["platform"] == "android":
        def rate(mode):
            return by_mode[mode]["androidFrames"]["exceededPercent"]
        result["pageBytes"] = records[0]["pageBytes"]
        result["deadlineMissDifferencePP"] = round(rate("rnkit") - rate("native"), 3)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("android", "ios", "macos", "windows", "web"))
    parser.add_argument("output", type=Path, help="New directory for per-launch results")
    parser.add_argument("--device", help="Booted iOS simulator UDID or Android serial")
    parser.add_argument("--pairs", type=int, default=6)
    parser.add_argument("--input", type=Path, help="WinUI or browser TRIAL log")
    args = parser.parse_args()
    if bool(args.input) != (args.platform in ("windows", "web")):
        parser.error("Supply --input for Windows and web only")
    if bool(args.device) != (args.platform in ("android", "ios")):
        parser.error("Supply --device for Android or iOS only")
    if args.pairs < 1:
        parser.error("--pairs must be positive")
    imported = []
    if args.input:
        for line in args.input.read_text(encoding="utf-8-sig").splitlines():
            if line.startswith("TRIAL "):
                imported.append(json.loads(line[6:]))
        require(len(imported) == args.pairs * 2, "Unexpected number of trials")
    args.output.mkdir(parents=True, exist_ok=False)
    if args.platform == "ios":
        command("xcrun", "simctl", "install", args.device, BUILT / "Trial.app")
    records = []
    for pair in range(args.pairs):
        for mode in MODES if pair % 2 == 0 else reversed(MODES):
            print(args.platform, pair + 1, mode, flush=True)
            if imported:
                data = imported[len(records)]
            elif args.platform == "android":
                data = android(args.device, mode)
            else:
                data = apple(args.platform, args.device, mode)
            path = args.output / f"{pair + 1:02d}-{mode}.json"
            path.write_text(json.dumps(data, ensure_ascii=False) + "\n", encoding="utf-8")
            require(data["mode"] == mode and data["platform"] == args.platform, "Wrong app response")
            validate(data)
            records.append(data)
    summary = summarize(records)
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()

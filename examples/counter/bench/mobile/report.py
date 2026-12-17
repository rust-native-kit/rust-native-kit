"""Summarize within-platform release trials. Preserve launch-level variability."""

import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
from statistics import median

MODES = ("native", "rnkit", "fabric")


def percentile(series, fraction):
    xs = sorted(series)
    return xs[math.ceil(len(xs) * fraction) - 1]


def validate(record):
    platform = record["platform"]
    if platform not in ("android", "ios") or record["mode"] not in MODES:
        raise ValueError("Unknown target or renderer")
    feedback = ("flat", "ripple", "steady") if platform == "android" else ("system",)
    if record["feedback"] not in feedback:
        raise ValueError("Unexpected feedback")
    if type(record["round"]) is not int or record["round"] < 1:
        raise ValueError("Invalid round")
    for field in ("readyNs", "elapsedNs", "cpuMs", "hz",
                  "pssKB" if platform == "android" else "residentKB"):
        value = record[field]
        if type(value) not in (int, float) or not math.isfinite(value) or value < 0:
            raise ValueError("Invalid " + field)
    if record["warmup"] != 20 or not 10 <= record["hz"] <= 240:
        raise ValueError("Unexpected warm-up count or refresh rate")
    if record["readyNs"] <= 0 or record["elapsedNs"] <= 0:
        raise ValueError("Missing timing")
    fields = ("drawNs", "commitNs") if platform == "android" else ("labelNs", "tickNs")
    first, last = [record[field] for field in fields]
    for field in (*fields, "budgetNs", "frameNs"):
        if any(type(s) is not int for s in record[field]):
            raise ValueError("Invalid nanoseconds in " + field)
    if len(first) != 120 or len(last) != 120 or any(a <= 0 or b < a for a, b in zip(first, last)):
        raise ValueError("Missing or out-of-order input samples")
    frames = record["frameNs"]
    budgets = record["budgetNs"]
    if not frames or len(frames) != len(budgets) or min(frames) < 0:
        raise ValueError("Invalid frames")
    if platform == "android":
        if type(record["droppedMetrics"]) is not int or record["droppedMetrics"] < 0:
            raise ValueError("Invalid dropped metric count")
        if record["feedback"] == "steady" and len(frames) < 480:
            raise ValueError("Diagnostic control did not sustain continuous rendering")
        for field in ("gpuNs", "commandsNs", "layoutNs", "drawWorkNs"):
            if len(record[field]) != len(frames) or any(type(x) is not int or x < 0 for x in record[field]):
                raise ValueError("Incomplete draw metrics")
    elif min(budgets) <= 0:
        raise ValueError("Invalid display link period")


def misses(record):
    # Android exposes the deadline of each actual rendered frame. On iOS
    # we only observe a display link. Mark intervals of 1.5 periods or more
    # separately, never equate these with the Android frame deadline.
    if record["platform"] == "android":
        return sum(t > d > 0 for t, d in zip(record["frameNs"], record["budgetNs"]))
    return sum(t >= d * 1.5 for t, d in zip(record["frameNs"], record["budgetNs"]))


def stats(runs, name):
    values = [v / 1e6 for r in runs for v in r[name]]
    launch = [percentile(r[name], .95) / 1e6 for r in runs]
    return {
        "p50": median(values), "p95": percentile(values, .95), "p99": percentile(values, .99),
        "launchP95Range": [min(launch), max(launch)]
    }


def deadlines(runs):
    # Both the platform deadline and the number of rendered frames can vary
    # with feedback. Show each budget separately so totals cannot hide this.
    groups = defaultdict(list)
    for run in runs:
        for index, budget in enumerate(run["budgetNs"]):
            if budget > 0:
                groups[round(budget / 1e6, 2)].append((
                    run["frameNs"][index] > budget,
                    run["gpuNs"][index] / 1e6,
                    run["layoutNs"][index] / 1e6,
                ))
    return [
        {"budgetMs": budget, "frames": len(data), "misses": sum(item[0] for item in data),
         "gpuP50Ms": median(item[1] for item in data),
         "layoutP50Ms": median(item[2] for item in data)}
        for budget, data in sorted(groups.items())
    ]


def metrics(runs):
    android = runs[0]["platform"] == "android"
    names = (["draw", "commit", "layout", "drawWork", "commands", "gpu"] if android
             else ["label", "tick"])
    frames = sum(len(r["frameNs"]) for r in runs)
    dropped = sum(r.get("droppedMetrics", 0) for r in runs)
    unknown = sum(d <= 0 for r in runs for d in r["budgetNs"])
    valid = frames - unknown
    if valid == 0:
        raise ValueError("No usable frame deadlines")
    missed = sum(misses(r) for r in runs)
    uncertainty = {
        "unavailableDeadlines": unknown, "droppedMetrics": dropped,
        "deadlines": deadlines(runs), "missCount": missed,
        "missPctBounds": [100 * missed / (frames + dropped),
                          100 * (missed + unknown + dropped) / (frames + dropped)]
    } if android else {}
    return {
        **uncertainty,
        "rounds": len(runs), "samples": 120 * len(runs), "frameCount": frames,
        "deadlineMissPct" if android else "displayLinkGapsPct":
            100 * missed / valid,
        "readyMs": median(r["readyNs"] / 1e6 for r in runs),
        "elapsedMs": median(r["elapsedNs"] / 1e6 for r in runs),
        "cpuMs": median(r["cpuMs"] for r in runs),
        "pssMiB" if android else "rssMiB": median(
            r["pssKB" if android else "residentKB"] / 1024 for r in runs
        ),
        **{name + "Ms": stats(runs, name + "Ns") for name in names + ["frame"]},
    }


def summarize(records, plan=None):
    groups = defaultdict(lambda: defaultdict(dict))
    apparatus = set()
    for r in records:
        validate(r)
        apparatus.add((r["platform"], r["model"], r["sdk"], round(r["hz"]), r.get("renderer")))
        runs = groups[r["feedback"]][r["mode"]]
        if r["round"] in runs:
            raise ValueError("Duplicate trial")
        runs[r["round"]] = r
    if len(apparatus) != 1:
        raise ValueError("Supply trials for one device, OS, renderer and refresh rate")
    platform, model, sdk, hz, renderer = apparatus.pop()
    if plan is not None:
        if (plan.get("platform") != platform or set(plan.get("variants", [])) != set(groups)
                or type(plan.get("rounds")) is not int or plan["rounds"] <= 0):
            raise ValueError("Session does not match the run plan")
    results = {}
    expected = None
    for feedback, modes in sorted(groups.items()):
        rounds = sorted(modes["native"].keys())
        if not rounds or any(sorted(modes[k].keys()) != rounds for k in MODES):
            raise ValueError(f"Unpaired rounds for {feedback}")
        if expected is None:
            count = plan["rounds"] if plan is not None else len(rounds)
            expected = list(range(1, count + 1))
        if rounds != expected:
            raise ValueError("Missing or nonconsecutive rounds for " + feedback)
        group = {k: metrics([modes[k][i] for i in rounds]) for k in MODES}
        primary = "commitMs" if platform == "android" else "tickMs"
        missed = "deadlineMissPct" if platform == "android" else "displayLinkGapsPct"
        latency = group["rnkit"][primary]["p95"] - group["native"][primary]["p95"]
        diff = group["rnkit"][missed] - group["native"][missed]
        comparison = {
            "rnkitMinusNativeP95Ms": latency,
            "rnkitMinusFabricP95Ms": group["rnkit"][primary]["p95"] - group["fabric"][primary]["p95"],
            "periodMs": 1000 / hz, "withinOnePeriod": latency < 1000 / hz,
            "rnkitMinusNativeP95ByRoundMs": [
                (percentile(modes["rnkit"][i][primary[:-2] + "Ns"], .95)
                 - percentile(modes["native"][i][primary[:-2] + "Ns"], .95)) / 1e6 for i in rounds
            ],
        }
        if platform == "android":
            worst = group["rnkit"]["missPctBounds"][1] - group["native"]["missPctBounds"][0]
            comparison.update({"rnkitMinusNativeMissPp": diff, "maximumDeltaPp": worst,
                               "withinOnePoint": worst <= 1})
        else:
            comparison["rnkitMinusNativeGapPp"] = diff
        group["comparison"] = comparison
        results[feedback] = group
    return {"platform": platform, "model": model, "sdk": sdk, "hz": hz, "renderer": renderer,
            "completeOrderCycles": len(expected) // 6,
            "balancedRounds": len(expected) % 6 == 0, "scenarios": results}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    data = [json.loads(p.read_text()) for p in sorted(args.directory.glob("*-*-*.json"))]
    plan = args.directory / "session.json"
    print(json.dumps(summarize(data, json.loads(plan.read_text()) if plan.exists() else None),
                     indent=2, allow_nan=False))

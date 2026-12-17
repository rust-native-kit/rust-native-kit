"""Validate paired photo trial logs and summarize without mixing environments."""
import csv
import json
import math
from pathlib import Path
from statistics import median
import sys


def read_trials(path):
    rows = [json.loads(line) for line in Path(path).read_text(encoding="utf8").splitlines() if line]
    variant = "rebuild" if "rebuild" in Path(path).stem else "rnkit"
    pair = ["native", variant, variant, "native"]
    if len(rows) < 4 or len(rows) % 4 or [r["engine"] for r in rows] != pair * (len(rows) // 4):
        raise ValueError(f"{path} needs complete, alternating pairs")
    for row in rows:
        if not 0 < row["mountMs"] < row["firstMs"] or row["firstMs"] < 440:
            raise ValueError(f"{path} expected delayed first image")
        if not 0 < row["startMiB"] or not 0 < row["afterMiB"] or row["closeMs"] < 0:
            raise ValueError(f"{path} invalid memory or close time")
        for part in ("down", "up"):
            segment = row[part]
            if (len(segment["frames"]) != 96 or segment["cpuMs"] <= 0 or segment["peakMiB"] <= 0
                    or any(not math.isfinite(f) or f <= 0 for f in segment["frames"])):
                raise ValueError(f"{path} invalid {part} sweep")
    return rows


def summarize(path):
    rows = read_trials(path)
    for engine in dict.fromkeys(r["engine"] for r in rows):
        runs = [r for r in rows if r["engine"] == engine]
        for part in ("down", "up"):
            values = sorted(t for row in runs for t in row[part]["frames"])
            info = dict(
                sample=Path(path).stem, engine=engine, direction=part, runs=len(runs),
                intervals=len(values), median_ms=median(values),
                p95_ms=values[math.ceil(len(values) * 0.95) - 1],
                over_25ms=sum(v > 25 for v in values),
                cpu_ms=median(r[part]["cpuMs"] for r in runs),
                mount_ms=median(r["mountMs"] for r in runs),
                first_four_ms=median(r["firstMs"] for r in runs),
                close_ms=median(r["closeMs"] for r in runs),
                peak_delta_MiB=median(max(r["down"]["peakMiB"], r["up"]["peakMiB"]) - r["startMiB"] for r in runs),
                after_delta_MiB=median(r["afterMiB"] - r["startMiB"] for r in runs),
            )
            yield {field: round(value, 3) if isinstance(value, float) else value
                   for field, value in info.items()}


if __name__ == "__main__":
    if not sys.argv[1:]:
        raise SystemExit("Pass the paths of paired frame logs")
    records = [item for path in sys.argv[1:] for item in summarize(path)]
    writer = csv.DictWriter(sys.stdout, fieldnames=list(records[0]))
    writer.writeheader()
    writer.writerows(records)

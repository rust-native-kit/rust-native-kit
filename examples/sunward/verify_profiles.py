#!/usr/bin/env python3
"""Check one or more complete Sunward reference runs from rnkit game profile.

Requires Pillow to check the two bundled scenes for HUD-only frames. Compare
game outcomes only for --fixed-step runs. Real-time replays advance by different
numbers of ticks when displays or workloads differ.
"""
import argparse
import csv
import json
import math
from pathlib import Path

try:
    from PIL import Image
except ImportError:
    raise SystemExit("Sunward screenshot checks require Pillow (python3 -m pip install Pillow)")

SCENES = ("SOLAR HARBOR", "MINT GROVE")
TRACE_HEADER = ["run", "frame", "interval_us", "main_schedule_us"]


def check_timings(row, intervals, schedule, require):
    """Recompute the report from the individual frames, including the slowest."""
    n = len(intervals)
    total = sum(intervals)
    require(n > 0 and n == len(schedule) == row["samples"] and total > 0,
            "empty or unpaired timing samples")
    require(row["frame_time_sum_us"] == total, "incorrect elapsed frame time")
    require(math.isclose(row["mean_fps"], n * 1_000_000 / total, rel_tol=1e-9),
            "incorrect mean FPS")
    require(math.isclose(row["max_frame_ms"], max(intervals) / 1000, rel_tol=1e-9),
            "incorrect maximum frame time")
    for field, hz in [("over_60hz", 60), ("over_30hz", 30), ("over_25ms", 40)]:
        require(row[field] == sum(t * hz > 1_000_000 for t in intervals),
                f"trace does not match {field}")
    for field, samples in [("frame_ms_p50_p95_p99", intervals),
                           ("main_schedule_ms_p50_p95_p99", schedule)]:
        ordered = sorted(samples)
        expected = [ordered[(n * p + 99) // 100 - 1] / 1000 for p in (50, 95, 99)]
        require(len(row[field]) == 3 and all(
            math.isclose(a, b, rel_tol=2e-7) for a, b in zip(row[field], expected)
        ), f"trace does not match {field}")


def check_trace(path, rows, totals, require):
    by_scene = {s["name"]: ([], []) for s in totals}
    with path.open(newline="", encoding="utf-8") as stream:
        reader = csv.reader(stream, strict=True)
        require(next(reader, None) == TRACE_HEADER, "invalid frame trace header")
        for run, row in enumerate(rows, 1):
            intervals, schedule = [], []
            for frame in range(61, 241):
                fields = next(reader, [])
                require(len(fields) == 4 and fields[:2] == [str(run), str(frame)],
                        f"expected run {run}, frame {frame} in trace")
                pair = fields[2:]
                require(all(s.isascii() and s.isdigit() and len(s) <= 10
                            and int(s) <= 0xFFFFFFFF for s in pair),
                        f"invalid time at run {run}, frame {frame}")
                intervals.append(int(fields[2]))
                schedule.append(int(fields[3]))
            check_timings(row, intervals, schedule, require)
            aggregate = by_scene[row["name"]]
            aggregate[0].extend(intervals)
            aggregate[1].extend(schedule)
        require(next(reader, None) is None, "unexpected extra frame trace rows")
    for total in totals:
        check_timings(total, *by_scene[total["name"]], require)


def check_scene(path, scene, size, fixed, require):
    """Check a small grid away from toolbars. Only valid for the reference art."""
    with Image.open(path, formats=("PNG",)) as image:
        require(image.size == size, f"{scene} screenshot size changed")
        require(image.mode in ("RGB", "RGBA"), f"{scene} expected an RGB screenshot")
        width, height = size
        pixels = image.load()
        stride = max(1, height // 160)
        count = matches = 0
        for y in range(height // 5, 4 * height // 5, stride):
            for x in range(3 * width // 10, 7 * width // 10, stride):
                r, g, b = pixels[x, y][:3]
                count += 1
                if scene == SCENES[0]:
                    matches += r > g + 14 and b > g + 3
                else:
                    matches += g > r + 20 and g > b + 7 and g > 75
        require(count and matches / count >= 0.10, f"{scene} missing level artwork")
        if fixed and scene == SCENES[1]:
            # The white robot is dashing on the right when frame 242 is captured.
            white = sum(
                min(pixels[x, y][:3]) > 222
                for y in range(height // 4, 3 * height // 4, stride)
                for x in range(width // 2, width, stride)
            )
            require(white >= 4, f"{scene} missing player in the recorded dash")


def check(folder, outcomes, *, require_trace=False, min_fps=None, max_p95_ms=None):
    def require(condition, message):
        if not condition:
            raise ValueError(f"{folder}: {message}")

    rows = json.loads((folder / "report.json").read_text())
    totals = json.loads((folder / "summary.json").read_text())
    require(len(totals) == 2 and {s["name"] for s in totals} == set(SCENES),
            "expected both scenes at one resolution each")
    require(len(rows) >= 2 and len(rows) % 2 == 0, "incomplete rounds")
    rounds = len(rows) // 2
    timing = rows[0]["timing"]
    require(timing in {"real_time", "tick_per_frame"}, "unknown time source")
    summary = []
    for scene in SCENES:
        samples = [r for r in rows if r["name"] == scene]
        require(sorted(r["round"] for r in samples) == list(range(1, rounds + 1)),
                f"{scene} missing or duplicate rounds")
        total = next(s for s in totals if s["name"] == scene)
        size = (total["width_px"], total["height_px"])
        check_scene(folder / (scene + ".png"), scene, size, timing == "tick_per_frame", require)
        for row in [*samples, total]:
            require(row["mode"] == "replay" and row["maps"] == "reference",
                    "use the original levels in replay mode")
            for key in ("timing", "adapter", "os", "arch", "width_px", "height_px"):
                require(row[key] == total[key], f"{scene} inconsistent {key}")
            require(row["timing"] == timing, "mixed time sources")
            require(0 <= row["over_30hz"] <= row["over_60hz"] <= row["samples"],
                    f"{scene} invalid budget counts")
            for key in ("frame_ms_p50_p95_p99", "main_schedule_ms_p50_p95_p99"):
                p50, p95, p99 = row[key]
                require(0 < p50 <= p95 <= p99 and math.isfinite(p99), f"{scene} invalid {key}")
        for key in ("samples", "over_30hz", "over_60hz"):
            require(sum(r[key] for r in samples) == total[key], f"{scene} mismatched {key}")
        for row in samples:
            require(row["warmup_frames"] == 60 and row["samples"] == 180,
                    f"{scene} sample count changed")
            if timing != "tick_per_frame":
                continue
            require(row["ticks"] == 240, f"{scene} expected 240 ticks")
            reference = outcomes.setdefault(scene, row)
            for key in ("game_ticks", "hearts", "score", "phase", "shards"):
                require(row[key] == reference[key], f"{scene} replay diverged at {key}")
            require(math.dist(row["player_position"], reference["player_position"]) <= 0.0001,
                    f"{scene} player position diverged")
        summary.append(total)
    trace = folder / "frames.csv"
    if require_trace or min_fps is not None or trace.exists() or any(
        "mean_fps" in r or "frame_time_sum_us" in r for r in [*rows, *totals]
    ):
        require(trace.is_file(), "missing frames.csv")
        check_trace(trace, rows, totals, require)
    for total in summary:
        scene = total["name"]
        if min_fps is not None:
            require(total["mean_fps"] >= min_fps,
                    f"{scene} mean {total['mean_fps']:.2f} FPS below {min_fps}")
        if max_p95_ms is not None:
            p95 = total["frame_ms_p50_p95_p99"][1]
            require(p95 <= max_p95_ms, f"{scene} p95 {p95:.3f} ms above {max_p95_ms} ms")
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folders", type=Path, nargs="+", help="directories containing report.json")
    parser.add_argument("--require-trace", action="store_true", help="reject older captures without frames.csv")
    parser.add_argument("--min-fps", type=float, help="minimum mean app FPS per scene, across all rounds")
    parser.add_argument("--max-p95-ms", type=float, help="maximum p95 frame interval in ms per scene")
    args = parser.parse_args()
    for value in (args.min_fps, args.max_p95_ms):
        if value is not None and (not math.isfinite(value) or value <= 0):
            parser.error("frame thresholds must be finite positive numbers")
    outcomes = {}
    for folder in args.folders:
        try:
            for record in check(folder, outcomes, require_trace=args.require_trace,
                                min_fps=args.min_fps, max_p95_ms=args.max_p95_ms):
                rate = f" · mean {record['mean_fps']:.2f} FPS" if "mean_fps" in record else ""
                print(folder, record["name"], record["timing"], record["samples"], "samples",
                      record["frame_ms_p50_p95_p99"], f"ms{rate}")
        except (OSError, KeyError, IndexError, ValueError, TypeError, csv.Error, Image.DecompressionBombError) as error:
            parser.error(str(error))


if __name__ == "__main__":
    main()

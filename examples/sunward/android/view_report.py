"""Validate and plot time-matched Android game view measurements offline."""
import argparse
import json
from pathlib import Path


def idle_schedule(samples):
    """Return elapsed milliseconds relative to the first warm idle sample."""
    if not isinstance(samples, list) or len(samples) < 2:
        raise ValueError("A control needs at least two idle measurements")
    plan = []
    for row in samples:
        if not isinstance(row, dict) or any(
            type(row.get(key)) is not int for key in ("cycle", "elapsed_ms")
        ):
            raise ValueError("Each sample needs an integer cycle and elapsed_ms")
        cycle, when = row["cycle"], row["elapsed_ms"]
        if not plan and (cycle != 1 or when < 0):
            raise ValueError("Expected a first-close baseline")
        if plan and (cycle <= plan[-1][0] or when <= plan[-1][1]):
            raise ValueError("Expected increasing cycles and timestamps")
        plan.append((cycle, when))
    return [(n, t - plan[0][1]) for n, t in plan]


METRICS = {
    "native_alloc_kib": ("네이티브 힙", "KiB"),
    "pss_kib": ("프로세스 PSS", "KiB"),
    "rss_kib": ("프로세스 RSS", "KiB"),
    "dalvik_alloc_kib": ("Java 힙", "KiB"),
    "threads": ("스레드", "개"),
    "android_views": ("Android 뷰", "개"),
    "view_roots": ("루트 뷰", "개"),
    "activities": ("활동 화면", "개"),
}


def counter(row, key):
    value = row.get(key)
    if type(value) is not int or not 0 <= value < 2**53:
        raise ValueError(f"Expected a non-negative integer for {key}")
    return value


def comparison(samples, control):
    """Match the requested observation schedule, keeping actual sampling jitter visible."""
    schedule = idle_schedule(samples)
    if not isinstance(control, list) or len(control) != len(samples):
        raise ValueError("Missing paired control samples")
    views = samples[0].get("views")
    if not isinstance(views, list) or len(views) != 1:
        raise ValueError("Expected one remaining game surface")
    delays = []
    for (cycle, offset), trial, other in zip(schedule, samples, control, strict=True):
        if not isinstance(other, dict) or counter(other, "cycle") != 1:
            raise ValueError("The control game should close exactly once")
        if (counter(other, "reference_cycle"), counter(other, "target_ms")) != (cycle, offset):
            raise ValueError(f"Control schedule mismatch at close {cycle}")
        if trial.get("views") != views or other.get("views") != views:
            raise ValueError(f"Different remaining surface at close {cycle}")
        counter(trial, "elapsed_ms")
        counter(trial, "cycle")
        when = counter(other, "elapsed_ms")
        if delays and when <= delays[-1]:
            raise ValueError("Expected increasing control timestamps")
        delays.append(when)
    series = []
    for key, (label, unit) in METRICS.items():
        # Some Android releases omit individual dumpsys counters.
        if any(row.get(key) is None for row in samples + control):
            continue
        series.append(dict(key=key, label=label, unit=unit,
                           trial=[counter(r, key) for r in samples],
                           control=[counter(r, key) for r in control]))
    if not series:
        raise ValueError("No shared memory or object counters")
    return dict(cycles=[n for n, _ in schedule], times=[t for _, t in schedule],
                actual=[t - delays[0] for t in delays], series=series)


def write_report(samples, control, dest):
    data = comparison(samples, control)
    template = Path(__file__).with_name("view_report.html").read_text(encoding="utf-8")
    # The data includes only built-in labels and validated numbers.
    markup = template.replace("@SAMPLES@", json.dumps(data, separators=(",", ":")))
    with dest.open("x", encoding="utf-8") as target:
        target.write(markup)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trial", type=Path, help="remount-idle.json")
    parser.add_argument("control", type=Path, help="control.json")
    parser.add_argument("--html", type=Path, required=True, help="new offline HTML report")
    args = parser.parse_args()
    try:
        write_report(json.loads(args.trial.read_text()), json.loads(args.control.read_text()),
                     args.html)
    except (OSError, ValueError) as exc:
        parser.error(str(exc))

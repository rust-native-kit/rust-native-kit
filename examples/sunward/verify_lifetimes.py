#!/usr/bin/env python3
"""Check the single-view diagnostic traces described in VALIDATION.ko.md.

Measure live application objects separately from OS footprint. Optional byte
and allocation budgets compare the settled end against the warm tenth close.
"""
import argparse
from collections import defaultdict
import csv
import io
import json
from pathlib import Path


def require(ok, message):
    if not ok:
        raise ValueError(message)


def empty(row, keys, where):
    for key in keys:
        require(row[key] == 0, f"{where}: {key}={row[key]}, expected 0")


def apple(data, count, require_immediate=False):
    rows = json.loads(data)
    transitions = [r["transition"] for r in rows]
    require(transitions[:count] == list(range(1, count + 1))
            and all(n == count for n in transitions[count:]),
            "expected one measurement for each iOS close")
    detailed = any("wgpu_at_close" in r for r in rows)
    sampled_late = any("wgpu_after_10" in r for r in rows)
    clock_keys = ("during_close", "at_return", "after_one", "after_idle", "extra_ticks")
    automatic = any("auto_clock" in r or any(k in r for k in clock_keys) for r in rows)
    for r in rows:
        n = r["transition"]
        require(r["opened"] == n and r["ticks"] > 0, f"close {n}: missing game ticks")
        require(r["layers_seen"] >= n and r["subviews_seen"] >= n,
                f"close {n}: native views were not tracked")
        if automatic:
            require(r.get("auto_clock", 1) == 1 and all(k in r for k in clock_keys),
                    f"close {n}: incomplete game clock measurements")
            empty(r, clock_keys, f"close {n}")
        if detailed:
            require(r["dimension"] == (2 if n % 2 else 3) and
                    r["before_gpu"] > 0 and r["active_frames"] >= 5,
                    f"close {n}: missing active 2D/3D scene or GPU resources")
            live, frame = r["wgpu_at_close"], r["gpu_release_frame"]
            if sampled_late:
                at_ten = r["wgpu_after_10"]
                micros = r["gpu_release_us"]
                if at_ten:
                    outcome = (f"released by callback {frame} ({micros/1000:.1f} ms)"
                               if frame else "still live at the end of observation")
                    raise ValueError(f"close {n}: {at_ten} GPU handles at callback 10, {outcome}")
                require((frame == 0 and micros == 0) or (frame > 0 and micros > 0),
                        f"close {n}: invalid GPU release time")
            require(r["creating_pipelines"] >= 0 and
                    ((live == 0 and frame == 0) or (live > 0 and 1 <= frame <= 10)),
                    f"close {n}: GPU handles did not drain within ten display callbacks")
            if require_immediate:
                empty(r, ("wgpu_at_close",), f"close {n}")
        empty(r, ("no_ticks", "main_worlds", "render_worlds", "wgpu_owned",
                  "wgpu_owned_sum", "root_views", "subviews", "metal_layers"), f"close {n}")
    if detailed:
        require(all(r["wait_frames"] == 10 for r in rows[:count]),
                "missing the tenth display callback after an iOS close")
        tail = rows[count-1:]
        require(all(a["wait_frames"] < b["wait_frames"] for a, b in zip(tail, tail[1:])),
                "iOS idle samples out of order")
        for r in tail[1:]:
            for key in ("wgpu_at_close", "gpu_release_frame", "before_gpu", "dimension"):
                require(r[key] == tail[0][key], f"final iOS sample changed {key}")
    require(rows[-1]["wait_frames"] >= 360, "missing the final iOS idle sample")
    return {r["transition"]: r for r in rows}


def macos(data, count):
    rows = csv.DictReader(io.StringIO(data), delimiter="\t")
    samples = {}
    for n, row in enumerate(rows, 1):
        require(None not in row, f"close {n}: unexpected TSV fields")
        r = {k: int(v) for k, v in row.items() if k != "mode"}
        require(r["cycle"] == n and row["mode"] == ("2D" if n % 2 else "3D"),
                f"close {n}: missing or out-of-order macOS scene")
        require(min(r["frames"], r["ticks"], r["before_gpu"]) > 0,
                f"close {n}: no active macOS game before shutdown")
        empty(r, ("after_gpu", "main_worlds", "render_worlds", "views",
                  "last_view", "in_window", "layers"), f"macOS close {n}")
        # Older recordings use a manually driven view and have no callback probe.
        if "observers" in r:
            empty(r, ("observers",), f"macOS close {n}")
        if "active_ticks" in r or "active_us" in r:
            require(0 <= r.get("active_ticks", -1) < r["ticks"] and
                    0 <= r.get("active_us", -1) <= (r["elapsed_ms"] + 1) * 1000,
                    f"close {n}: invalid macOS playback interval")
        if "game_us" in r:
            # Allow the partial tick carried into this interval and the
            # rounding of both clock readings to integer microseconds.
            require(0 <= r["game_us"] <= (r["elapsed_ms"] + 1) * 1000 and
                    0 <= r.get("active_ticks", -1) <= 1 + (r["game_us"] + 1) * 60 // 1_000_000,
                    f"close {n}: simulation exceeded the 60 Hz tick budget")
        require(n == 1 or r["elapsed_ms"] > samples[n - 1]["elapsed_ms"],
                f"close {n}: invalid timestamp")
        samples[n] = r
    require(len(samples) == count, f"expected {count} macOS closes, got {len(samples)}")
    return samples


def parse_events(data):
    if data.lstrip().startswith("["):
        return json.loads(data)
    rows = []
    for line in data.splitlines():
        if not line.strip():
            continue
        event, *values = line.split()
        row = {"event": event}
        for item in values:
            name, value = item.split("=", 1)
            row[name] = int(value) if value.isdecimal() else value
        rows.append(row)
    return rows


def android(data, count, *, after_gc=False, require_collected=False):
    require(not require_collected or after_gc, "collection checks require --after-gc")
    rows = parse_events(data)
    groups = defaultdict(list)
    for row in rows:
        groups[row["event"]].append(row)
    order = ("pre_drop", "post_drop", "callback", "screen_dropped",
             "native_destroyed", "texture_released")
    for name in order:
        size = len(groups[name])
        require(size == count, f"{name}: expected {count} events, got {size}")
    # Several events can share the same millisecond. Check the recorded
    # sequence as well as the clock, including across consecutive games.
    actual = [r["event"] for r in rows if r["event"] in order]
    require(actual == list(order) * count, "out-of-order Android lifecycle events")
    require(all(a["elapsed_ms"] <= b["elapsed_ms"] for a, b in zip(rows, rows[1:])),
            "Android event timestamps moved backwards")
    resources = (
        "surfaces textures buffers texture_views samplers bind_groups shader_modules "
        "compute_pipelines render_pipelines bind_group_layouts pipeline_layouts "
        "command_encoders command_buffers query_sets external_textures pipeline_caches "
        "render_bundles compute_passes render_passes render_bundle_encoders"
    ).split()
    worlds = ["windows", "main_worlds", "render_worlds"]
    devices = ["devices", "queues", "adapters"]
    capacity_keys = ("view_slots", "texture_slots", "slot_bytes")
    if any(k in r for r in groups["java"] for k in capacity_keys):
        slots = {tuple(r[k] for k in capacity_keys) for r in groups["java"]}
        require(len(slots) == 1,
                "Android diagnostic tracking storage changed during the test")
        views, textures, size = slots.pop()
        require(min(views, textures) >= count and size > 0,
                "insufficient Android diagnostic tracking capacity")
    for n, batch in enumerate(zip(*(groups[name] for name in order)), 1):
        before, after, callback, screen, destroy, release = batch
        require(before["closed"] == n-1 and all(r["closed"] == n for r in batch[1:]),
                f"close {n}: mismatched lifecycle events")
        require(before["main_worlds"] == before["render_worlds"] == 1
                and min(before[k] for k in ("textures", "buffers", "shader_modules")) > 0,
                f"close {n}: no active game before shutdown")
        empty(after, worlds + resources, f"close {n}")
        empty(callback, worlds + ["jobs"], f"close callback {n}")
        empty(screen, ("screens", "jobs", "windows"), f"unmount {n}")
        require(all(a["elapsed_ms"] <= b["elapsed_ms"] for a, b in zip(batch, batch[1:]))
                and destroy["native_textures"] == 1 and release["native_textures"] == 0,
                f"close {n}: missing or premature SurfaceTexture release")
    samples = {}
    released = 0
    for i, r in enumerate(rows):
        if r["event"] == "texture_released":
            released += 1
        if r["event"] != "expired":
            continue
        n = r["closed"]
        require(1 <= n <= count and n == released and n not in samples,
                f"invalid idle sample {n}")
        delay = r["elapsed_ms"] - groups["post_drop"][n - 1]["elapsed_ms"]
        require(delay >= 5000, f"close {n}: premature device expiry sample at {delay} ms")
        require(0 <= r["workers"] <= 2, f"close {n}: idle worker limit exceeded")
        empty(r, worlds + resources + devices + ["screens", "jobs", "native_textures"],
              f"idle after close {n}")
        checks = rows[i + 1:i + 4]
        require([x["event"] for x in checks] == ["java", "gc_requested", "java"]
                and all(x["created"] == n for x in checks),
                f"close {n}: missing Java weak-reference samples")
        for sample in (checks[0], checks[2]):
            # A released Java wrapper may still be waiting for collection.
            empty(sample, ("live_unreleased",), f"idle after close {n}")
            require(all(0 <= sample[k] <= n for k in ("java_views", "java_textures")),
                    f"close {n}: invalid Java weak-reference count")
            require(sample["java_textures"] == sample["released"],
                    f"close {n}: inconsistent Java SurfaceTexture count")
        if after_gc:
            # Older traces count Java objects after the request but have no
            # second Rust measurement. Never substitute the pre-GC counters.
            measured = rows[i + 4] if i + 4 < len(rows) else {}
            require(measured.get("event") == "gc_settled"
                    and measured["closed"] == measured["created"] == n
                    and measured["elapsed_ms"] >= checks[1]["elapsed_ms"] + 350,
                    f"close {n}: missing Rust sample after the GC request")
            empty(measured, worlds + ["screens", "jobs", "native_textures"],
                  f"after GC request {n}")
            if require_collected:
                require(checks[2]["elapsed_ms"] >= checks[1]["elapsed_ms"] + 350,
                        f"close {n}: early Java collection sample")
                empty(checks[2], ("java_views", "java_textures"),
                      f"still reachable after GC request at close {n}")
            samples[n] = measured
        else:
            samples[n] = r
    require(count in samples, "missing the final Android idle sample")
    return samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    platform = parser.add_mutually_exclusive_group(required=True)
    platform.add_argument("--macos", type=Path, help="macOS lifetime example TSV")
    platform.add_argument("--ios", type=Path, help="iOS single-view lifetime.json")
    platform.add_argument("--android", type=Path, help="Android view-qa.tsv or events JSON")
    parser.add_argument("--cycles", required=True, type=int)
    parser.add_argument("--require-immediate", action="store_true",
                        help="fail on iOS GPU handles present at the instant the view closes")
    parser.add_argument("--after-gc", action="store_true",
                        help="report Android Rust counters 350 ms after requesting GC")
    parser.add_argument("--require-collected", action="store_true",
                        help="with --after-gc, also require all tracked Java wrappers to be gone")
    parser.add_argument("--max-extra-bytes", type=int)
    parser.add_argument("--max-extra-allocations", type=int)
    parser.add_argument("--html", type=Path, help="save a chart in a new, standalone HTML file")
    args = parser.parse_args()
    if args.cycles <= 10:
        parser.error("--cycles must exceed the warm-up of 10 closes")
    if args.after_gc and not args.android:
        parser.error("--after-gc is only available for Android")
    if args.require_immediate and not args.ios:
        parser.error("--require-immediate needs --ios")
    if args.require_collected and not args.after_gc:
        parser.error("--require-collected needs --after-gc")
    samples = None
    failure = None
    data = None
    try:
        data = (args.macos or args.ios or args.android).read_text()
        if args.macos:
            samples = macos(data, args.cycles)
        elif args.ios:
            samples = apple(data, args.cycles, args.require_immediate)
            if "wgpu_at_close" in samples[1]:
                delayed = sum(r["wgpu_at_close"] > 0 for r in samples.values())
                latest = max(r["gpu_release_frame"] for r in samples.values())
                print(f"iOS closes with GPU handles at return: {delayed}/{args.cycles}, "
                      f"all released by display callback {latest}")
                if "gpu_release_us" in samples[1]:
                    longest = max(r["gpu_release_us"] for r in samples.values())
                    print(f"Longest observed delay until GPU handles reached zero: {longest/1000:.1f} ms")
        else:
            samples = android(data, args.cycles, after_gc=args.after_gc,
                              require_collected=args.require_collected)
            print("After GC request" if args.after_gc else "At device cache expiry")
        require(10 in samples, "missing the warm baseline after 10 closes")
        print("close   live Rust allocations   live Rust bytes")
        for cycle in sorted(samples):
            if (args.android or cycle in (1, 10, 25, 50, 75, args.cycles) or cycle % 100 == 0):
                row = samples[cycle]
                print(f"{cycle:5} {row['rust_allocations']:23,} {row['rust_bytes']:17,}")
        from diagnostics.lifetime_report import changes
        cycles = sorted(samples)
        for key, limit in (("rust_allocations", args.max_extra_allocations),
                           ("rust_bytes", args.max_extra_bytes)):
            delta = samples[args.cycles][key] - samples[10][key]
            print(f"{key} (10 to {args.cycles}): {delta:+,}")
            count, last = changes(cycles, [samples[n][key] for n in cycles])
            if last is not None:
                print(f"  {count} observed change(s) after close 10, last between "
                      f"{cycles[last-1]} and {cycles[last]}, "
                      f"{len(cycles)-last-1} later samples unchanged")
            if limit is not None:
                require(delta <= limit, f"{key} increase exceeds {limit:,}")
    except (ValueError, KeyError, TypeError, OSError) as exc:
        failure = f"lifetime check failed: {exc}"
    # A completed run can fail a limit. Keep the chart and the failing exit
    # status so the offending close is still inspectable.
    if args.html and data is not None:
        from diagnostics.lifetime_report import write_report
        try:
            events = parse_events(data) if args.android else None
            write_report(args, samples, data, events, failure)
            print(f"Lifetime report in {args.html}")
        except (ValueError, KeyError, TypeError, OSError, IndexError) as exc:
            prefix = f"{failure}\n" if failure else ""
            parser.error(f"{prefix}cannot create report: {exc}")
    if failure:
        parser.error(failure)
    print(f"Verified {args.cycles} game view lifecycles")


if __name__ == "__main__":
    main()

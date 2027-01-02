"""Render verified view-lifetime counters without linking tools into the game."""
import json
from pathlib import Path
import re


def _numbers(values):
    # Keep untrusted event strings and non-finite numbers out of the chart.
    if not all(type(n) is int and 0 <= n < (1 << 53) for n in values):
        raise ValueError("expected non-negative integer samples")
    return values


def changes(cycles, values):
    """Compare adjacent observations. A gap in the trace is not a measurement."""
    base = cycles.index(10)
    steps = [i for i in range(base + 1, len(cycles)) if values[i] != values[i - 1]]
    return len(steps), steps[-1] if steps else None


def _android_series(args, cycles, events, add):
    idle = {r["closed"]: i for i, r in enumerate(events) if r["event"] == "expired"}
    # The checker already verifies the order of these three adjacent samples.
    for offset, name, label in [(1, "before", "수거 요청 전"), (3, "after", "수거 요청 후")]:
        rows = [events[idle[n] + offset] for n in cycles]
        for key, title in [("java_views", "Java 뷰"), ("java_textures", "Java 텍스처")]:
            add(key + "_" + name, title + " · " + label, "개", [r[key] for r in rows])
    add("workers", "유휴 스레드", "개", [events[idle[n]]["workers"] for n in cycles])

    # Only pair OS counters with the matching capture from the same run.
    folder = args.android.parent / "android"
    checkpoints = folder / "checkpoints.json"
    trace = folder / "view-qa.tsv"
    if (checkpoints.is_file() and trace.is_file()
            and trace.read_bytes() == args.android.read_bytes()):
        records = json.loads(checkpoints.read_text())
        if [r["cycle"] for r in records] == cycles:
            for key, title in [("native_alloc_kib", "네이티브 힙"), ("pss_kib", "전체 PSS")]:
                if all(r.get(key) is not None for r in records):
                    add(key, title, "KiB", [r[key] for r in records])


def payload(args, samples, data, events, failure):
    if samples is None and failure and args.ios:
        # A late GPU drain is a failed run even when all its counters were
        # recorded. Present those observations without rerunning a weaker check.
        rows = json.loads(data)
        samples = {r["transition"]: r for r in rows}
        if (list(samples) != list(range(1, args.cycles + 1))
                or rows[-1]["wait_frames"] < 360):
            raise ValueError("incomplete iOS trace")
    if not samples or 10 not in samples or args.cycles not in samples:
        raise ValueError("missing warm baseline or final sample")
    cycles = _numbers(sorted(samples))
    rows = [samples[n] for n in cycles]
    series = []

    def add(key, label, unit, values):
        series.append(dict(key=key, label=label, unit=unit, values=_numbers(values)))

    def field(key, label, unit):
        if all(key in r for r in rows):
            add(key, label, unit, [r[key] for r in rows])

    add("rust_bytes", "Rust 할당량", "B", [r["rust_bytes"] for r in rows])
    add("rust_allocations", "Rust 할당 수", "건", [r["rust_allocations"] for r in rows])
    for metric in series:
        metric["changes"], metric["lastChange"] = changes(cycles, metric["values"])
    if args.android:
        platform = "Android"
        _android_series(args, cycles, events, add)
    elif args.ios:
        platform = "iOS"
        field("during_close", "호스트 해제 직후 콜백", "개")
        field("at_return", "종료 함수 반환 직후 콜백", "개")
        field("after_one", "첫 화면 갱신 후 콜백", "개")
        field("after_idle", "관찰 종료 시 콜백", "개")
        field("extra_ticks", "닫은 후 진행된 게임 틱", "틱")
        field("wgpu_at_close", "직후 GPU 핸들", "개")
        field("wgpu_after_10", "10번째 갱신 후 GPU 핸들", "개")
        if all(not r.get("wgpu_at_close") or r.get("gpu_release_frame") for r in rows):
            field("gpu_release_us", "GPU 해제까지", "µs")
        field("creating_pipelines", "생성 중인 파이프라인", "개")
        field("footprint_bytes", "프로세스 메모리", "B")
        field("dimension", "장면", "D")
    else:
        platform = "macOS"
        field("before_gpu", "닫기 전 GPU 핸들", "개")
        field("after_gpu", "닫은 후 GPU 핸들", "개")
        field("views", "남은 뷰", "개")
        field("layers", "남은 레이어", "개")
        field("observers", "남은 화면 갱신 콜백", "개")
        field("frames", "게임 화면 갱신", "회")
        field("active_ticks", "관측 구간의 게임 틱", "틱")
        field("active_us", "관측 구간의 경과 시간", "µs")
        field("game_us", "게임에 전달한 시간", "µs")
    failed = re.search(r"\bclose (\d+)\b", failure or "")
    return dict(platform=platform, cycles=cycles, series=series, error=failure,
                issue=int(failed[1]) if failed else None, afterGc=args.after_gc,
                collected=args.require_collected, immediate=args.require_immediate,
                bytesLimit=args.max_extra_bytes, countLimit=args.max_extra_allocations)


def write_report(args, samples, data, events, failure):
    chart = payload(args, samples, data, events, failure)
    template = Path(__file__).with_name("lifetime.html").read_text(encoding="utf-8")
    encoded = json.dumps(chart, ensure_ascii=False, allow_nan=False).replace("<", "\\u003c")
    html = template.replace("@LIFETIME_DATA@", encoded)
    with args.html.open("x", encoding="utf-8") as dest:
        dest.write(html)

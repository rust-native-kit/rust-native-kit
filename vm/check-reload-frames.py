#!/usr/bin/env python3
"""Measure ordinary screen changes in an isolated macOS preview."""
import argparse
import json
import os
from pathlib import Path
import queue
import re
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time

KIT = Path(__file__).resolve().parents[1]
FIXTURE = KIT / "vm/fixtures/frames"


def project(app, cli):
    subprocess.run([cli, "init", app, "--targets", "macos", "--kit-path", KIT, "--no-ai"],
                   check=True)
    with (app / "Cargo.toml").open("a") as manifest:
        manifest.write((FIXTURE / "dependencies.toml").read_text())
    for source in FIXTURE.glob("*.rs"):
        (app / "src" / source.name).write_text(source.read_text())


def screen(blue, extra):
    code = (FIXTURE / "lib.rs").read_text()
    if blue:
        code = code.replace("235, 20, 20", "20, 20, 235")
    if extra:
        code = code.replace("row! {", 'button("Extra"), row! {')
    return code


def samples(path, start, target):
    # The two processes use the system clock for a common epoch. Reject
    # discontinuities. An observed frame can lag the actual display.
    deadline = time.monotonic() + 5
    seen = []
    while time.monotonic() < deadline:
        if path.exists():
            lines = path.read_bytes().split(b"\n")[:-1]
            seen = []
            for line in reversed(lines):
                before, after, pair = line.decode().split()
                if int(before) < start:
                    break
                seen.append((int(before), int(after), pair))
            seen.reverse()
            if len(seen) >= 3 and all(s[2] == target for s in seen[-3:]):
                return seen
        time.sleep(.01)
    raise RuntimeError(f"Expected {target} in the test window, recent samples {seen[-4:]}")


def analyze(start, seen, old, new):
    previous = start
    first = None
    gaps = []
    unexpected = []
    for before, after, pair in seen:
        if not previous <= before <= after:
            raise RuntimeError("System clock moved during sampling")
        gaps.append(after - previous)
        previous = after
        if pair == new and first is None:
            first = after
        if pair != new and (pair != old or first is not None):
            unexpected.append(pair)
    if first is None:
        raise RuntimeError("No frame with the new color")
    return dict(first_ms=round((first - start) / 1e6, 1), samples=len(seen),
                max_gap_ms=round(max(gaps) / 1e6, 1), unexpected=unexpected)


def verify(app, cli, rounds):
    source = app / "src/lib.rs"
    log = app / "target/frames.tsv"
    lines = queue.Queue()
    dev = subprocess.Popen([cli, "dev", "macos"], cwd=app, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           env=dict(os.environ, RNKIT_TRACE_WATCH="1"))

    def read():
        for line in dev.stdout:
            lines.put((time.time_ns(), line.rstrip()))
        lines.put((0, None))

    def wait_for(pattern, timeout):
        until = time.monotonic() + timeout
        while True:
            try:
                stamp, line = lines.get(timeout=max(0, until - time.monotonic()))
            except queue.Empty as e:
                raise TimeoutError(pattern) from e
            if line is None or re.search(
                r"panicked at|error\[|^error:|VM unavailable|Hot reload is off|Using native dev|"
                r"Keeping the last working screen|Build or launch failed|VM update failed", line
            ):
                raise RuntimeError(line)
            yield stamp, line
            if re.search(pattern, line):
                return

    try:
        threading.Thread(target=read, daemon=True).start()
        boot = list(wait_for(r"VM ready #1 \(macos, pid \d+\)", 300))
        pid = re.search(r"pid (\d+)", boot[-1][1])[1]
        start = time.time_ns()
        subprocess.run([cli, "press", "Start", "--target", "macos"], cwd=app, check=True,
                       stdout=subprocess.DEVNULL, timeout=15)
        samples(log, start, "RG")
        blue = extra = False
        results = []
        for i in range(rounds):
            for kind in ("property", "structure"):
                if kind == "structure":
                    extra = not extra
                old = "BG" if blue else "RG"
                blue = not blue
                new = "BG" if blue else "RG"
                code = screen(blue, extra)
                start = time.time_ns()
                source.write_text(code)
                stats = dict(kind=kind, round=i + 1)
                for stamp, line in wait_for(r"^(Patched|Updated) macos in ", 20):
                    if stamp < start:
                        continue
                    if line.startswith("Watch "):
                        stats.setdefault("watch_ms", round((stamp - start) / 1e6, 1))
                    if match := re.fullmatch(r"Compiled (\S+) in (\d+)ms(?: \((.+)\))?", line):
                        stats.setdefault("compiler", []).append(dict(
                            crate=match[1], ms=int(match[2]), mode=match[3] or "separate"))
                    if match := re.search(r"VM guest (\d+)ms, translation (\d+)ms", line):
                        stats.update(guest_ms=int(match[1]), translate_ms=int(match[2]))
                    if match := re.search(r"VM delivery \d+ bytes in (\d+)ms", line):
                        stats["delivery_ms"] = int(match[1])
                    if "VM ready #" in line and f"pid {pid})" not in line:
                        raise AssertionError("Preview restarted")
                    if line.startswith(("Patched ", "Updated ")):
                        if line.startswith("Patched ") != (kind == "property"):
                            raise AssertionError(f"Unexpected path for {kind}: {line}")
                        stats["ack_ms"] = round((stamp - start) / 1e6, 1)
                stats.update(analyze(start, samples(log, start, new), old, new))
                print(json.dumps(stats), flush=True)
                results.append(stats)
        for kind in ("property", "structure"):
            rows = [s for s in results if s["kind"] == kind]
            median = statistics.median(r["first_ms"] for r in rows)
            print(f"{kind} first observed color, median {median:.1f} ms, {len(rows)} saves")
        return results
    finally:
        if dev.poll() is None:
            dev.send_signal(signal.SIGINT)
            try:
                dev.wait(timeout=10)
            except subprocess.TimeoutExpired:
                dev.kill()
                dev.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, default=KIT / "target/release/rnkit", nargs="?")
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--require-combined", action="store_true",
                        help="Check that every structural save runs a single combined rustc call.")
    args = parser.parse_args()
    if sys.platform != "darwin" or not 1 <= args.rounds <= 25:
        parser.error("Use a graphical macOS session and 1 to 25 rounds.")
    cli = args.cli.resolve()
    with tempfile.TemporaryDirectory(prefix="rnkit-frames-") as tmp:
        app = Path(tmp).resolve() / "framecheck"
        project(app, cli)
        results = verify(app, cli, args.rounds)
        if args.out:
            with args.out.open("x") as stream:
                json.dump(results, stream, indent=2)
        if any(row["unexpected"] for row in results):
            sys.exit("Unexpected or missing window samples. Inspect the per-save records.")
        if args.require_combined:
            for row in results:
                modes = [call["mode"] for call in row.get("compiler", [])]
                expected = ["app and guest"] if row["kind"] == "structure" else []
                if modes != expected:
                    sys.exit(f"Unexpected compiler calls in round {row['round']} "
                             f"({row['kind']}): expected {expected}, got {modes}")

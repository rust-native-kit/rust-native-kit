#!/usr/bin/env python3
"""Exercise the running Android demo on a dedicated emulator, preserving user maps.

Start on the harbor with "Resize game" and "Two views" in the landscape demo.
This sends input only while the demo is in the foreground. No port forwarding
or root is needed. The device must support RGBA or RGBX screencap output.
The optional resume test takes the two-view demo through Home and back.
The early-close test requests teardown as soon as two surfaces are visible,
without waiting for the 3D game's first rendered frame.
The lifetime test requires a separate instrumented build (see diagnostics/).
Use --control-from with a previous remount-idle.json to close the second
game once, then observe the first game for the same elapsed intervals.
"""
import argparse
import gzip
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import time
from xml.etree import ElementTree

if __package__:
    from .view_report import idle_schedule, write_report
else:
    from view_report import idle_schedule, write_report

APP = "dev.rnkit.gamehost"


def lifetime_checkpoints(cycles):
    """Include warm-up, intermediate snapshots on long runs and the final close."""
    checks = {1, 10, cycles}
    if cycles < 50:
        checks.update(range(5, cycles, 5))
    checks.update(range(25, min(100, cycles), 25))
    checks.update(range(100, cycles, 100))
    return checks


def memory_counters(data):
    """Separate process footprint from allocations, including across Android versions."""
    def count(label):
        match = re.search(r"\b" + re.escape(label) + r":\s+(\d+)", data)
        return int(match[1]) if match else None

    def allocated(heap):
        # The final three columns are Size, Alloc and Free. Ignore the compact
        # summary below the table, which also contains a "Native Heap:" row.
        row = re.search(r"^\s*" + heap + r" Heap[ \t]+([\d \t]+)$", data, re.MULTILINE)
        fields = row[1].split() if row else []
        return int(fields[-2]) if len(fields) >= 6 else None

    return {
        "pss_kib": count("TOTAL PSS"),
        "native_alloc_kib": allocated("Native"),
        "dalvik_alloc_kib": allocated("Dalvik"),
        "android_views": count("Views"),
        "view_roots": count("ViewRootImpl"),
        "activities": count("Activities"),
    }


def screen_size(raw):
    if len(raw) < 16:
        raise ValueError("Missing Android screenshot header")
    w, h, fmt = struct.unpack_from("<III", raw)
    if fmt not in (1, 2) or len(raw) != w * h * 4 + 16 or w < h:
        raise ValueError(f"Expected landscape RGBA or RGBX screencap, got {w}x{h} format {fmt}")
    return w, h


def single_view_pixels(raw):
    """The diagnostic demo alternates between the grove and an empty native panel."""
    w, h = screen_size(raw)
    green = light = 0
    for row in range(20, 40):
        for col in range(34, 90):
            pixel = (h * row // 54) * w + w * col // 120
            i = 16 + 4 * pixel
            r, g, b = raw[i:i+3]
            green += g > r + 20 and g > b + 7 and g > 75
            light += min(r, g, b) > 215
    return round(green / 1120, 3), round(light / 1120, 3)


def scene_pixels(raw, dual):
    """Count the harbor sunset and grove greens, excluding controls and system bars."""
    w, h = screen_size(raw)

    def fraction(left, right, match, area=False):
        hits = 0
        radius = max(1, h // 100)
        # Harbor's narrow layout uses mint letters for the controls. Only a
        # green patch extending horizontally and vertically counts as terrain.
        offsets = (0, 4 * radius, 4 * w * radius) if area else (0,)
        for row in range(20):
            y = h * (50 + row) // 100
            for col in range(20):
                x = w * (left * 20 + (right - left) * col) // 2000
                pos = 16 + 4 * (y * w + x)
                hits += all(match(*raw[pos+d:pos+d+3]) for d in offsets)
        return round(hits / 400, 3)

    sky = fraction(22 if dual else 32, 45 if dual else 65,
                   lambda r, g, b: r > g + 14 and b > g + 3)
    grove = fraction(72, 88, lambda r, g, b: g > r + 20 and g > b + 7 and g > 75, area=True)
    background = fraction(72, 88, lambda r, g, b: min(r, g, b) > 224)
    return sky, grove, background


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serial", required=True, help="e.g. emulator-5554")
    parser.add_argument("--cycles", type=int, default=100)
    parser.add_argument("--mode", choices=["resize", "remount", "both", "resume",
                                           "early-close", "lifetime"],
                        default="both", help="both runs resize and remount")
    parser.add_argument("--idle-checks", action="store_true",
                        help="also wait for cache expiry after the first and every tenth remount")
    parser.add_argument("--control-from", type=Path, metavar="REMOUNT_IDLE_JSON",
                        help="observe one warm remount for the duration of a previous run")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    app = "dev.rnkit.gameqa" if args.mode == "lifetime" else APP
    if not re.fullmatch(r"emulator-\d+", args.serial):
        parser.error("Specify a dedicated test emulator")
    if not 1 <= args.cycles <= 2000:
        parser.error("--cycles must be 1..2000")
    if args.mode == "lifetime" and args.cycles <= 10:
        parser.error("lifetime requires more than 10 cycles for a warm baseline")
    if args.idle_checks and args.mode not in ("remount", "both"):
        parser.error("--idle-checks requires remount or both")
    control = None
    if args.control_from:
        if args.idle_checks or args.mode not in ("remount", "both"):
            parser.error("--control-from runs its own single remount")
        try:
            reference_samples = json.loads(args.control_from.read_text())
            control = idle_schedule(reference_samples)
        except (OSError, ValueError) as exc:
            parser.error(str(exc))
        args.mode, args.cycles = "remount", 1
    args.out.mkdir(parents=True, exist_ok=False)
    cmd = [os.environ.get("ADB", "adb"), "-s", args.serial]

    def shell(*command):
        return subprocess.check_output(
            [*cmd, "shell", *command], timeout=18, text=True
        ).strip()

    def focused():
        windows = shell("dumpsys", "window", "displays")
        return [s for s in windows.splitlines() if "mCurrentFocus=Window{" in s]

    def check_foreground():
        if not any(app + "/" in line for line in focused()):
            raise RuntimeError("The foreground window changed. Stopping before input.")

    def button_centers():
        check_foreground()
        raw = subprocess.check_output(
            [*cmd, "exec-out", "uiautomator", "dump", "/dev/tty"], timeout=20
        ).decode()
        start = raw.index("<hierarchy")
        tree = ElementTree.fromstring(raw[start:raw.index("</hierarchy>")+12])
        buttons = {}
        for n in tree.iter("node"):
            if n.get("package") != app:
                continue
            x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.attrib["bounds"]))
            buttons[n.get("text")] = (str((x1+x2)//2), str((y1+y2)//2))
        return buttons

    def views():
        return re.findall(r"TextureView:\s*(\d+x\d+)", shell("dumpsys", "gfxinfo", app))

    def wait_for_change(condition):
        until = time.monotonic() + 8
        while time.monotonic() < until:
            surfaces = views()
            if condition(surfaces):
                return surfaces
            time.sleep(0.08)
        raise RuntimeError(f"Surface change timed out. Last sizes {surfaces}")

    pid = shell("pidof", app)
    if not pid.isdigit():
        raise RuntimeError("Open the RNKit game host demo first")
    started = time.monotonic()

    def tap(pos):
        check_foreground()
        shell("input", "tap", *pos)

    def measure(index, current):
        elapsed = round((time.monotonic() - started) * 1000)
        if shell("pidof", app) != pid:
            raise RuntimeError("The app process restarted")
        data = shell("dumpsys", "meminfo", pid)
        status = shell("run-as", app, "cat", f"/proc/{pid}/status")
        return {
            "cycle": index, "elapsed_ms": elapsed, "views": current,
            **memory_counters(data),
            "rss_kib": int(re.search(r"VmRSS:\s+(\d+)", status)[1]),
            "threads": int(re.search(r"Threads:\s+(\d+)", status)[1]),
        }

    def capture(name):
        check_foreground()
        with (args.out / (name + ".png")).open("wb") as f:
            subprocess.run([*cmd, "exec-out", "screencap", "-p"], stdout=f,
                           timeout=20, check=True)

    def screenshot():
        check_foreground()
        # Android's toybox includes gzip. Avoid transferring a full RGBA
        # buffer over adb every time the test checks a transition.
        data = subprocess.check_output([*cmd, "exec-out", "screencap | gzip -1"], timeout=12)
        return gzip.decompress(data)

    def wait_for_pixels(dual, name):
        start = time.monotonic()
        while True:
            raw = screenshot()
            # Home may rotate the display to portrait. Surface sizes can be
            # restored before the compositor has finished rotating the image.
            width, height = struct.unpack_from("<II", raw)
            if args.mode == "resume" and width < height and time.monotonic() - start < 8:
                time.sleep(0.08)
                continue
            sky, grove, background = scene_pixels(raw, dual)
            elapsed = time.monotonic() - start
            if sky >= 0.08 and background < 0.25 and (grove >= 0.15 if dual else grove < 0.08):
                return {"sky": sky, "grove": grove, "background": background,
                        "wait_ms": round(elapsed * 1000)}
            if elapsed > 8:
                capture(name + "-failed")
                raise RuntimeError(
                    f"Scene did not appear at {name}: sky={sky}, grove={grove}, blank={background}"
                )
            time.sleep(0.08)

    if args.mode == "lifetime":
        buttons = button_centers()
        if views() or "Show game" not in buttons:
            raise RuntimeError("Start the instrumented single-view demo on its empty screen")

        def panel(visible):
            wait_for_change(lambda sizes: len(sizes) == int(visible))
            until = time.monotonic() + 20
            while time.monotonic() < until:
                green, light = single_view_pixels(screenshot())
                if (green > 0.1 if visible else green < 0.01 and light > 0.88):
                    return dict(green=green, light=light)
                time.sleep(0.1)
            raise RuntimeError(f"Unexpected panel, visible={visible}, green={green}, light={light}")

        records, checkpoints = [], []
        checks = lifetime_checkpoints(args.cycles)
        trace = args.out / "view-qa.tsv"
        panel(False)
        before = measure(0, [])
        (args.out / "before-open.json").write_text(json.dumps(before, indent=2))
        for index in range(1, args.cycles + 1):
            tap(buttons["Show game"])
            opened = panel(True)
            if index == 1:
                leave = button_centers()["Hide game"]
                capture("playing")
            tap(leave)
            closed = panel(False)
            records.append(dict(cycle=index, opened=opened, closed=closed))
            if index not in checks:
                continue
            # Wait for the worker timeout and both diagnostic Java samples.
            time.sleep(6.4)
            check_foreground()
            if views():
                raise RuntimeError("The closed view reappeared")
            sample = measure(index, [])
            checkpoints.append(sample)
            print("lifetime", sample, flush=True)
            trace.write_bytes(subprocess.check_output(
                [*cmd, "exec-out", "run-as", app, "cat", "files/view-qa.tsv"], timeout=20
            ))
            (args.out / "checkpoints.json").write_text(json.dumps(checkpoints, indent=2))
            (args.out / "pixels.json").write_text(json.dumps(records, indent=2))
        capture("closed")
        verify = Path(__file__).resolve().parents[1] / "verify_lifetimes.py"
        subprocess.run([sys.executable, str(verify), "--android", str(trace),
                        "--cycles", str(args.cycles)], check=True)
        return

    if args.mode == "early-close":
        single = views()
        if len(single) != 1:
            raise RuntimeError("Start the early-close test with just the harbor visible")
        enter = button_centers()["Two views"]
        # A complete round trip establishes the position of the close button.
        # It is excluded from the rapid iterations and used as their baseline.
        tap(enter)
        dual = wait_for_change(lambda sizes: len(sizes) == 2)
        wait_for_pixels(True, "early-close-warm")
        leave = button_centers()["One view"]
        tap(leave)
        wait_for_change(lambda sizes: sizes == single)
        wait_for_pixels(False, "early-close-baseline")
        samples = [measure(0, single)]
        timings = []
        for index in range(1, args.cycles + 1):
            start = time.monotonic()
            tap(enter)
            wait_for_change(lambda sizes: sizes == dual)
            close = time.monotonic()
            tap(leave)
            wait_for_change(lambda sizes: sizes == single)
            timings.append({"cycle": index, "request_close_ms": round((close-start)*1000),
                            "back_to_single_ms": round((time.monotonic()-close)*1000)})
            if index == 1 or index % 10 == 0 or index == args.cycles:
                pixels = wait_for_pixels(False, f"early-close-{index}")
                sample = dict(measure(index, single), pixels=pixels)
                print("early-close", sample, flush=True)
                samples.append(sample)
                (args.out / "early-close.json").write_text(json.dumps(samples, indent=2))
                (args.out / "timings.json").write_text(json.dumps(timings, indent=2))
        time.sleep(6)
        check_foreground()
        current = views()
        if current != single:
            raise RuntimeError(f"Unexpected surfaces after rapid closes: {current}")
        (args.out / "settled.json").write_text(json.dumps(measure(args.cycles, current), indent=2))
        # A normal open after the burst must still render both scenes.
        tap(enter)
        wait_for_change(lambda sizes: sizes == dual)
        wait_for_pixels(True, "early-close-reopen")
        capture("reopen")
        tap(leave)
        wait_for_change(lambda sizes: sizes == single)
        wait_for_pixels(False, "early-close-final")
        capture("final")
        return

    if args.mode == "resume":
        single = views()
        if len(single) != 1:
            raise RuntimeError("Start the resume test with just the harbor visible")
        tap(button_centers()["Two views"])
        dual = wait_for_change(lambda sizes: len(sizes) == 2)
        wait_for_pixels(True, "resume-start")
        capture("resume-before")
        samples = [measure(0, dual)]
        for index in range(1, args.cycles + 1):
            check_foreground()
            shell("input", "keyevent", "KEYCODE_HOME")
            # Give the activity time to stop, and avoid capturing the launcher.
            time.sleep(1.25)
            if not any("launcher" in line.lower() for line in focused()):
                raise RuntimeError("Expected the emulator Home screen after leaving the game")
            shell("am", "start", "-W", "-n", app + "/dev.rnkit.app_rnkit_game_host.MainActivity")
            check_foreground()
            current = wait_for_change(lambda sizes: sorted(sizes) == sorted(dual))
            pixels = wait_for_pixels(True, f"resume-{index}")
            sample = measure(index, current)
            sample["pixels"] = pixels
            samples.append(sample)
            print("resume", sample, flush=True)
            (args.out / "resume.json").write_text(json.dumps(samples, indent=2))
        capture("resume-after")
        tap(button_centers()["One view"])
        wait_for_change(lambda sizes: sizes == single)
        wait_for_pixels(False, "resume-restored")
        time.sleep(6)
        settled = measure(args.cycles, views())
        (args.out / "resume-settled.json").write_text(json.dumps(settled, indent=2))
        return

    for name, enter, leave in [("resize", "Resize game", "Expand game"),
                               ("remount", "Two views", "One view")]:
        if args.mode not in [name, "both"]:
            continue
        start = views()
        if len(start) != 1:
            raise RuntimeError(f"Expected one active surface, got {start}")
        buttons = button_centers()
        if enter not in buttons:
            raise RuntimeError(f"Cannot find {enter} in the foreground demo")
        states = [measure(0, start)]
        wait_for_pixels(False, name + "-start")
        other_button = None
        frames = []
        idle = []
        record_idle = args.idle_checks and name == "remount"

        def after_idle(index):
            # No forced GC. Compare the same screen after the five-second
            # render-device cache has expired, including across cold reopens.
            time.sleep(6)
            check_foreground()
            current = views()
            if current != start:
                raise RuntimeError(f"Surface changed while idle at {index}: {current}")
            sample = measure(index, current)
            print(name, "settled", sample, flush=True)
            if record_idle:
                idle.append(sample)
                (args.out / (name + "-idle.json")).write_text(json.dumps(idle, indent=2))
            return sample

        for i in range(1, args.cycles+1):
            tap(buttons[enter])
            if name == "resize":
                other = wait_for_change(lambda s: len(s) == 1 and s != start)
            else:
                other = wait_for_change(lambda s: len(s) == 2)
            opened = wait_for_pixels(name == "remount", f"{name}-{i}-open")
            if i == 1:
                other_button = button_centers()[leave]
                capture(name + "-during")
            if i == args.cycles:
                time.sleep(1)
                capture(name+"-last")
            tap(other_button)
            current = wait_for_change(lambda s: s == start)
            restored = wait_for_pixels(False, f"{name}-{i}-restore")
            frames.append({"cycle": i, "open": opened, "restored": restored})
            (args.out / (name + "-pixels.json")).write_text(json.dumps(frames, indent=2))
            if i % 10 == 0 or i == 1 or i == args.cycles:
                time.sleep(0.4)
                sample = measure(i, current)
                sample["intermediate"] = other
                states.append(sample)
                print(name, sample, flush=True)
                (args.out / (name+".json")).write_text(json.dumps(states, indent=2))
                if record_idle and i < args.cycles:
                    after_idle(i)
        capture(name+"-after")
        settled = after_idle(args.cycles)
        (args.out / (name + "-settled.json")).write_text(json.dumps(settled, indent=2))
        if control:
            # All control samples have one actual remount. Keep the paired
            # experiment's cycle separate from the number of real closes.
            records = [dict(settled, reference_cycle=1, target_ms=0)]
            baseline = started + settled["elapsed_ms"] / 1000
            for reference, offset in control[1:]:
                time.sleep(max(0, baseline + offset / 1000 - time.monotonic()))
                check_foreground()
                current = views()
                if current != start:
                    raise RuntimeError(f"Expected the original game surface, got {current}")
                sample = measure(1, current)
                records.append(dict(sample, reference_cycle=reference, target_ms=offset))
                print("control", records[-1], flush=True)
                (args.out / "control.json").write_text(json.dumps(records, indent=2))
            wait_for_pixels(False, "control-final")
            capture("control-final")
            write_report(reference_samples, records, args.out / "comparison.html")


if __name__ == "__main__":
    main()

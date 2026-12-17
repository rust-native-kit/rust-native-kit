"""Exercise the Fold Notes sample on a dedicated Pixel 9 Pro Fold emulator."""
import argparse
import re
import subprocess
import time
import xml.etree.ElementTree as ET
from pathlib import Path

PACKAGE = "dev.rnkit.app_foldnotes"
ACTIVITY = PACKAGE + "/.MainActivity"


def run(serial, captures, geometry):
    if not re.fullmatch(r"emulator-\d+", serial):
        raise ValueError("Use a disposable Android emulator")

    def adb(*args):
        return subprocess.check_output(["adb", "-s", serial, *map(str, args)],
                                       text=True, timeout=30).strip()

    def shell(*args):
        return adb("shell", *args)

    def angle(degrees):
        adb("emu", "sensor", "set", "hinge-angle0", degrees)

    def rotate(*direction):
        shell("wm", "user-rotation", *direction)

    def tree():
        data = adb("exec-out", "uiautomator", "dump", "/dev/tty")
        if "<hierarchy" not in data or "</hierarchy>" not in data:
            return {}
        root = ET.fromstring(data[data.index("<hierarchy"):data.index("</hierarchy>") + 12])
        return {n.get("text"): tuple(map(int, re.findall(r"-?\d+", n.get("bounds"))))
                for n in root.iter("node") if n.get("text") and n.get("package") == PACKAGE}

    def tap(bounds):
        left, top, right, bottom = bounds
        shell("input", "tap", (left + right) // 2, (top + bottom) // 2)

    def check(name, label, count, draft=True):
        until = time.monotonic() + 23
        needed = {label, "Count", "aerang" if draft else "Draft",
                  f"Count {count} / length {6 if draft else 0}"}
        while True:
            nodes = tree()
            if needed <= nodes.keys():
                break
            if time.monotonic() > until:
                raise RuntimeError(f"{name} expected {needed}, got {nodes}")
        width, height = map(int, re.search(r"Physical size: (\d+)x(\d+)", shell("wm", "size")).groups())
        if label.startswith("Horizontal"):
            width, height = height, width
        left, top, right, bottom = nodes["aerang" if draft else "Draft"]
        if label.startswith("Vertical Half"):
            assert abs((left + right) / 2 - width / 4) < 4 and right < width / 2, nodes
        elif label.startswith("Horizontal Half"):
            assert bottom < height / 2 and abs((left + right) / 2 - width / 2) < 4, nodes
        else:
            assert abs((left + right) / 2 - width / 2) < 4, nodes
        dpi = int(re.search(r"Physical density: (\d+)", shell("wm", "density"))[1])
        assert abs((right - left) * 160 / dpi - 228) < 1, nodes
        if captures:
            captures.mkdir(exist_ok=True, parents=True)
            display = "1" if label == "Single display" else "0"
            listing = shell("dumpsys", "SurfaceFlinger", "--display-id")
            display_id = re.search(rf"Display (\d+) \(HWC display {display}\)", listing)[1]
            with (captures / (name + ".png")).open("wb") as out:
                subprocess.run(["adb", "-s", serial, "exec-out", "screencap", "-p", "-d", display_id],
                               check=True, stdout=out, timeout=10)
        print(name, label, count, (left, top, right, bottom), flush=True)
        return nodes

    initial = re.search(r"hinge-angle0 = (\d+(?:\.\d+)?)", adb("emu", "sensor", "get", "hinge-angle0"))
    if not initial:
        raise ValueError("Missing hinge-angle0 sensor")
    original_rotation = shell("wm", "user-rotation").split()
    original_features = shell("settings", "get", "global", "display_features")
    if geometry and original_features != "null":
        raise ValueError("Use --seed-geometry only on a fresh emulator without display_features")
    try:
        angle(180)
        rotate("lock", 0)
        if geometry:
            if "2076x2152" not in shell("wm", "size"):
                raise ValueError("Expected a Pixel 9 Pro Fold inner display")
            shell("settings put global display_features 'fold-[1038,0,1038,2152]'")
        shell("input", "keyevent", "KEYCODE_WAKEUP")
        shell("wm", "dismiss-keyguard")
        shell("am", "start", "-W", "-S", "-n", ACTIVITY)
        nodes = check("flat", "Vertical Flat shared", 0, False)
        tap(nodes["Count"])
        tap(nodes["Draft"])
        shell("input", "text", "aerang")
        shell("input", "keyevent", "KEYCODE_BACK")
        angle(90)
        nodes = check("book", "Vertical HalfOpen split", 1)
        tap(nodes["Count"])
        rotate("lock", 1)
        nodes = check("tabletop", "Horizontal HalfOpen split", 2)
        tap(nodes["Count"])
        angle(180)
        check("flat-landscape", "Horizontal Flat shared", 3)
        rotate("lock", 0)
        check("return", "Vertical Flat shared", 3)
        angle(0)
        until = time.monotonic() + 10
        while "1080x2424" not in shell("wm", "size"):
            if time.monotonic() > until:
                raise ValueError("Outer display did not activate")
            time.sleep(0.2)
        shell("input", "keyevent", "KEYCODE_WAKEUP")
        shell("wm", "dismiss-keyguard")
        shell("am", "start", "-W", "-n", ACTIVITY)
        check("outside", "Single display", 3)
        angle(90)
        check("reopen", "Vertical HalfOpen split", 3)
        shell("input", "keyevent", "KEYCODE_HOME")
        angle(180)
        shell("am", "start", "-W", "-n", ACTIVITY)
        check("resume", "Vertical Flat shared", 3)
    finally:
        shell("am", "force-stop", PACKAGE)
        if geometry:
            shell("settings", "delete", "global", "display_features")
        rotate(*original_rotation)
        angle(initial[1])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("serial")
    parser.add_argument("--captures", type=Path, help="Record the dedicated emulator display")
    parser.add_argument("--seed-geometry", action="store_true",
                        help="Temporarily supply a missing 2076x2152 inner display crease")
    args = parser.parse_args()
    run(args.serial, args.captures, args.seed_geometry)

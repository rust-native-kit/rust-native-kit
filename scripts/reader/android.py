"""Run the installed reader on a selected Android test device."""
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

PACKAGE = "dev.rnkit.app_reader"


def adb(serial, *args):
    return subprocess.check_output(["adb", "-s", serial, *args], text=True, timeout=25)


def controls(serial):
    data = adb(serial, "exec-out", "uiautomator", "dump", "/dev/tty")
    if "<hierarchy" not in data or "</hierarchy>" not in data:
        raise ValueError("Could not read the accessibility tree")
    root = ET.fromstring(data[data.index("<hierarchy"):data.index("</hierarchy>") + 12])
    return {n.get("text"): n.attrib for n in root.iter("node")
            if n.get("package") == PACKAGE and n.get("text")}


def check(serial):
    result = adb(serial, "shell", "am", "start", "-W", "-S", "-n", PACKAGE + "/.MainActivity")
    if "Status: ok" not in result:
        raise RuntimeError(result)
    try:
        for step in range(23):
            page = step + 1 if step < 11 else 23 - step
            nodes = controls(serial)
            previous = nodes.get("Previous page", {})
            following = nodes.get("Next page", {})
            if (f"{page} / 12" not in nodes or
                    previous.get("enabled") != str(page > 1).lower() or
                    following.get("enabled") != str(page < 12).lower()):
                raise ValueError(f"Expected page {page}, got {nodes!r}")
            if step == 22:
                break
            button = following if step < 11 else previous
            if button["clickable"] != "true":
                raise ValueError("Button is not clickable")
            left, top, right, bottom = map(int, re.findall(r"-?\d+", button["bounds"]))
            adb(serial, "shell", "input", "tap", str((left + right) // 2), str((top + bottom) // 2))
        print("Reader passed, all 22 touch actions and both disabled states")
    finally:
        adb(serial, "shell", "am", "force-stop", PACKAGE)


if __name__ == "__main__":
    check(sys.argv[1])

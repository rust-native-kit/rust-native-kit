"""Verify cold start, redelivery, Back, rotation and refusal on a test emulator."""
import re
import subprocess
import sys
import time
from urllib.parse import quote
import xml.etree.ElementTree as ET

PACKAGE = "dev.rnkit.app_routebook"


def check(serial):
    def adb(*args):
        return subprocess.check_output(["adb", "-s", serial, *args], text=True, timeout=30).strip()

    def open_link(path):
        uri = "rnkit-routebook://" + quote(path, safe="/%")
        result = adb("shell", "am", "start", "-W", "-a", "android.intent.action.VIEW",
                     "-d", uri, "-p", PACKAGE)
        if "Status: ok" not in result:
            raise RuntimeError(result)

    def screen(label):
        until = time.monotonic() + 15
        while True:
            xml = adb("exec-out", "uiautomator", "dump", "/dev/tty")
            if "<hierarchy" in xml:
                tree = ET.fromstring(xml[xml.index("<hierarchy"):xml.index("</hierarchy>") + 12])
                nodes = {elem.get("text"): elem for elem in tree.iter("node")
                         if elem.get("package") == PACKAGE and elem.get("text")}
                if label in nodes:
                    print("Found", label, flush=True)
                    return nodes[label]
            if time.monotonic() > until:
                raise ValueError("Expected " + label)
            time.sleep(0.1)

    def tap(label):
        bounds = screen(label).get("bounds")
        left, top, right, bottom = map(int, re.findall(r"-?\d+", bounds))
        adb("shell", "input", "tap", str((left + right) // 2), str((top + bottom) // 2))

    def back():
        adb("shell", "input", "keyevent", "KEYCODE_BACK")

    rotation = adb("shell", "cmd", "window", "user-rotation").split()
    if rotation[0] not in ("free", "lock"):
        raise RuntimeError("Unknown emulator rotation mode")
    adb("shell", "am", "force-stop", PACKAGE)
    try:
        open_link("open/diary/42/봄")
        screen("봄 산책")
        pid = adb("shell", "pidof", PACKAGE)
        open_link("open/chat")
        screen("Chat list")
        tap("Diary")
        screen("봄 산책")
        for path in ("open/diary/42/봄", "invalid/chat", "open/diary%2F42", "open/denied"):
            open_link(path)
            screen("봄 산책")
        back()
        screen("Entry 42")
        # Rotation must never replay the last external URL.
        open_link("open/chat")
        screen("Chat list")
        tap("Diary")
        screen("Entry 42")
        adb("shell", "cmd", "window", "user-rotation", "lock", "1")
        time.sleep(1)
        screen("Entry 42")
        back()
        screen("Diary list")
        assert adb("shell", "pidof", PACKAGE) == pid
        print("Cold, warm, duplicate, invalid, retained tab, rotation and Back passed")
    finally:
        adb("shell", "cmd", "window", "user-rotation", *rotation)
        adb("shell", "am", "force-stop", PACKAGE)


if __name__ == "__main__":
    check(sys.argv[1])

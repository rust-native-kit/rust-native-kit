"""Evict reusable thumbnails on an Android memory notification with visible pictures."""
import json
import secrets
import subprocess
import sys
import time


def pressure(serial):
    package = "dev.rnkit.counter.debug"
    token = secrets.token_hex(10)
    adb = ["adb", "-s", serial]
    command = ["shell", "am", "start", "-W", "-S", "-n", package + "/dev.rnkit.PhotoTrialActivity",
               "--es", "engine", "rnkit", "--es", "pressure", token]
    message = subprocess.check_output(adb + command, timeout=45, text=True)
    if "Status: ok" not in message:
        raise RuntimeError(message)
    sent = False
    until = time.monotonic() + 15
    while time.monotonic() < until:
        filename = "pressure.json" if sent else "pressure-ready"
        reply = subprocess.run(adb + ["exec-out", "run-as", package, "cat", "files/" + filename],
                               capture_output=True, timeout=5, text=True)
        if not sent and reply.stdout.strip() == token:
            # Let the OS issue UI_HIDDEN. Android rejects a background
            # trim level while the process is still in the foreground.
            subprocess.run(adb + ["shell", "am", "start", "-W", "-a", "android.intent.action.MAIN",
                                  "-c", "android.intent.category.HOME"],
                           timeout=8, check=True, stdout=subprocess.DEVNULL)
            sent = True
        elif sent and reply.stdout.startswith("{"):
            result = json.loads(reply.stdout)
            if result.pop("token") == token:
                if result["before"] <= 0 or result["after"] != 0 or result["visible"] is not True:
                    raise ValueError(result)
                return result
        time.sleep(0.1)
    raise RuntimeError(f"No complete memory result, trim sent = {sent}. Check adb logcat.")


if __name__ == "__main__":
    print(json.dumps(pressure(sys.argv[1])))

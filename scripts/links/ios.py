"""Drive real iOS cold and warm links while XCTest checks the same session."""
from pathlib import Path
import subprocess
import sys

PHOTO = "open/diary/42/%EB%B4%84"
STEPS = {"photo": [PHOTO], "chat": ["open/chat"],
         "duplicate": [PHOTO], "invalid": ["wrong/chat"],
         "separator": ["open/diary%2F42"], "denied": ["open/denied"],
         "entry": ["open/diary/42"]}


def check(device, runner, app):
    subprocess.run(["xcrun", "simctl", "install", device, app], check=True)
    cmd = ["xcodebuild", "-project", "Reader.xcodeproj", "-scheme", "ReaderTests",
           "-configuration", "Release", "-destination", "platform=iOS Simulator,id=" + device,
           "-derivedDataPath", str(runner / "build"), "-parallel-testing-enabled", "NO",
           "-jobs", "1", "ARCHS=arm64", "test-without-building"]
    seen = []
    with subprocess.Popen(cmd, cwd=runner, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as task:
        for line in task.stdout:
            print(line.rstrip(), flush=True)
            if "RNKIT_LINK_REQUEST_" in line:
                key = line.partition("RNKIT_LINK_REQUEST_")[2].strip()
                if key in STEPS and key not in seen:
                    seen.append(key)
                    for path in STEPS[key]:
                        subprocess.run(["xcrun", "simctl", "openurl", device, "rnkit-routebook://" + path],
                                       timeout=8, check=True)
    if task.returncode or seen != list(STEPS):
        raise SystemExit(f"Test did not exercise every link. Steps received {seen}")
    print("iOS cold and warm links, refusals, preserved tab and Back passed")


if __name__ == "__main__":
    check(sys.argv[1], Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve())

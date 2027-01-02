"""Run the installed RNKit lifecycle check on one Android emulator. No input injection."""
import argparse
import csv
import io
import json
from pathlib import Path
import re
import subprocess
import time

APP = "dev.rnkit.gameviewcheck"
ACTIVITY = f"{APP}/dev.rnkit.app_rnkit_lifetime.MainActivity"


def memory(report):
    def count(label):
        m = re.search(r"\b" + re.escape(label) + r":\s+(\d+)", report)
        return int(m[1]) if m else None

    def allocated(kind):
        row = re.search(r"^\s*" + kind + r" Heap[ \t]+([\d \t]+)$", report, re.M)
        # Android lists size, allocated, free in the last three columns.
        return int(row[1].split()[-2]) if row and len(row[1].split()) >= 6 else None

    return dict(pss_kib=count("TOTAL PSS"), native_kib=allocated("Native"),
                dalvik_kib=allocated("Dalvik"), views=count("Views"),
                roots=count("ViewRootImpl"), activities=count("Activities"))


def rows(text):
    if not text.endswith("\n"):
        text = text[:text.rfind("\n") + 1]
    return [{k: v if k == "stage" else None if v == "NA" else int(v)
             for k, v in row.items()} for row in csv.DictReader(io.StringIO(text))]


def verify(data, cycles, compare_gc=False, implicit=False):
    i, previous_draws = 0, 0
    for n in range(1, cycles + 1):
        stages = ["active", "closed"]
        if n in (1, 10, 25, 50, 75, cycles) or n % 100 == 0:
            stages.append("idle")
            if compare_gc:
                stages.append("after_gc")
        for stage in stages:
            if i == len(data):
                raise ValueError(f"missing {stage} at {n}")
            row = data[i]
            i += 1
            if (row["stage"], row["created"], row["ready"], row["errors"]) != (stage, n, n, 0):
                raise ValueError(f"unexpected sample {row}")
            target = n - int(stage == "active")
            for key in ("scenes_dropped", "worlds_dropped"):
                if row[key] != target:
                    raise ValueError(f"bad {key} at {row}")
            for key in ("first", "second", "late"):
                if row[key] != (0 if implicit else target):
                    raise ValueError(f"bad {key} at {row}")
            if implicit and stage in ("idle", "after_gc") and row["event_sinks_dropped"] != n:
                raise ValueError(f"event receiver retained at {row}")
            if stage == "active" and row["draws"] - previous_draws < 2:
                raise ValueError(f"no render callbacks at {row}")
            if stage == "closed":
                previous_draws = row["draws"]
            if stage in ("idle", "after_gc"):
                if stage == "idle" and row["elapsed_ms"] - data[i - 2]["elapsed_ms"] < 6000:
                    raise ValueError(f"device may still be cached at {row}")
                if row["draws"] != previous_draws:
                    raise ValueError(f"late draw at {row}")
    if i != len(data):
        raise ValueError("extra records")


def run(serial, cycles, destination, compare_gc, implicit):
    def shell(*args, required=True):
        result = subprocess.run(["adb", "-s", serial, "shell", *args], check=required,
                                timeout=12, text=True, capture_output=True)
        return result.stdout if result.returncode == 0 else ""

    if (not re.fullmatch(r"emulator-\d+", serial)
            or shell("getprop", "ro.kernel.qemu").strip() != "1"):
        raise ValueError("this check is for an explicitly selected Android emulator")
    if not 1 <= cycles <= 1000:
        raise ValueError("cycle limit outside 1..1000")
    destination.mkdir(parents=True, exist_ok=False)
    before = shell("run-as", APP, "cat", "files/lifetime.csv", required=False)
    print(shell("am", "start", "-W", "-S", "-n", ACTIVITY), flush=True)
    pid = shell("pidof", APP, required=False).strip()
    if not pid.isdigit():
        raise RuntimeError("app did not start")
    snapshots = {}
    deadline = time.monotonic() + 90
    previous = ""
    while time.monotonic() < deadline:
        csv_text = shell("run-as", APP, "cat", "files/lifetime.csv", required=False)
        if csv_text and csv_text != previous and csv_text != before:
            data = rows(csv_text)
            if data:
                previous = csv_text
                (destination / "samples.csv").write_text(csv_text, encoding="utf-8")
                last = data[-1]
                deadline = time.monotonic() + 45
                if last["errors"] != 0:
                    raise ValueError(f"mount order violation {last}")
                stage = last["stage"]
                if stage in ("idle", "after_gc"):
                    n = last["created"]
                    if shell("pidof", APP).strip() != pid:
                        raise RuntimeError("process restarted during sampling")
                    report = shell("dumpsys", "meminfo", pid)
                    current = rows(shell("run-as", APP, "cat", "files/lifetime.csv"))
                    if not current or current[-1] != last:
                        raise RuntimeError("mount started during external memory sample")
                    key = str(n) if stage == "idle" else f"{n}_after_gc"
                    snapshots[key] = memory(report)
                    (destination / "meminfo.json").write_text(
                        json.dumps(snapshots, indent=2) + "\n", encoding="utf-8")
                    print(stage, n, last["rust_bytes"], last["rust_blocks"],
                          last["threads"], snapshots[key], flush=True)
                    if n >= cycles and stage == ("after_gc" if compare_gc else "idle"):
                        verify(data, cycles, compare_gc, implicit)
                        if len(snapshots) != sum(r["stage"] in ("idle", "after_gc") for r in data):
                            raise RuntimeError("missed idle measurement")
                        print("verified", n, "mounts,", n if implicit else 3 * n,
                              "retired receivers" if implicit else "close callbacks", flush=True)
                        return
        time.sleep(0.65)
    raise RuntimeError("lifecycle check stopped advancing")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--serial", required=True)
    parser.add_argument("--cycles", type=int, default=100)
    parser.add_argument("--compare-gc", action="store_true")
    parser.add_argument("--implicit", action="store_true")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    run(args.serial, args.cycles, args.output, args.compare_gc, args.implicit)

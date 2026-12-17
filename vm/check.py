"""Build a real RNKit guest, run specification tests, replay it and optionally measure timing."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import platform
import re
from gate import evaluate, medians
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
CASES = ("native", "host-wasmi", "host-rnkit", "wasmi", "rnkit-plain", "rnkit-optimized")


def cargo(*args, capture=False):
    result = subprocess.run(["cargo", *args], cwd=ROOT, text=True,
                            stdout=subprocess.PIPE if capture else None, check=True)
    return result.stdout


def measure(text):
    samples = {}
    for name, mid, high in re.findall(r"^(\S+)\s+p50\s+([0-9.]+) us\s+p95\s+([0-9.]+) us$", text, re.M):
        if name in samples or not 0 < float(mid) <= float(high):
            raise ValueError(f"invalid measurement for {name}")
        samples[name] = dict(p50=float(mid), p95=float(high))
    if set(samples) != set(CASES) or "27 batches match" not in text:
        raise ValueError(f"incomplete reader check\n{text}")
    return samples


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--runs", type=int, help="opt in to timing the reader this many times")
    parser.add_argument("--appkit", action="store_true", help="also drive AppKit buttons on macOS")
    parser.add_argument("--out", type=Path, help="write a new JSON report")
    parser.add_argument("--require-faster", action="store_true",
                        help="fail unless RNKit beats wasmi on both paired paths")
    options = parser.parse_args()
    if options.appkit and platform.system() != "Darwin":
        parser.error("--appkit requires macOS")
    if options.require_faster and options.runs is None:
        options.runs = 5
    if options.require_faster and options.runs < 5:
        parser.error("--require-faster needs at least five runs")
    if options.runs is not None and options.runs < 1:
        parser.error("at least one run is required")
    if options.out and options.out.exists():
        parser.error("choose a new report file")

    cargo("fmt", "--all", "--", "--check")
    cargo("clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings")
    cargo("test", "--workspace", "--locked", "--", "--nocapture")
    cargo("test", "--example", "coverage", "--locked", "--", "--nocapture")
    cargo("check", "--lib", "--no-default-features", "--locked")
    target = Path(json.loads(cargo("metadata", "--no-deps", "--format-version=1",
                                   "--locked", capture=True))["target_directory"])
    cargo("build", "-p", "rnkit-vm-reader", "--target", "wasm32-unknown-unknown",
          "--release", "--locked")
    wasm = target / "wasm32-unknown-unknown/release/rnkit_vm_reader.wasm"
    with tempfile.TemporaryDirectory(prefix="rnkit-vm-") as temp:
        image = Path(temp) / "reader.rnkb"
        cargo("run", "--release", "--locked", "--bin", "rnkit-vmc", "--", wasm, image)
        cargo("run", "--release", "--locked", "--no-default-features", "--example",
              "replay", "--", image)
        if options.runs is None:
            cargo("run", "--release", "--locked", "--example", "reader", "--", wasm, "--verify-only")
        if options.appkit:
            cargo("run", "--release", "--locked", "--no-default-features", "--features", "appkit",
                  "--example", "appkit", "--", image)
        fingerprint = {p.suffix: {"bytes": p.stat().st_size,
                       "sha256": sha256(p.read_bytes()).hexdigest()} for p in (wasm, image)}
    if options.runs is None:
        if options.out:
            with options.out.open("x") as f:
                json.dump(dict(schema=2, os=platform.system(), arch=platform.machine(),
                               wasm_guest=fingerprint, lifecycle_checked=True, command_batches_checked=27,
                               appkit_checked=options.appkit), f, indent=2)
                f.write("\n")
        return
    runs = []
    for i in range(options.runs):
        text = cargo("run", "--quiet", "--release", "--locked", "--example", "reader",
                     "--", wasm, capture=True)
        if i == 0:
            print(*text.splitlines()[:2], sep="\n")
        runs.append(measure(text))
    results = medians(runs)
    for name, timing in results.items():
        print(f"{name:16} {timing['p50']:7.3f} / {timing['p95']:7.3f} us (median p50 / p95)")
    if options.out:
        with options.out.open("x") as f:
            json.dump(dict(schema=1, os=platform.system(), arch=platform.machine(),
                           rustc=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                           wasm_guest=fingerprint, unit="microseconds per event, batch averages",
                           batches=31, events_per_batch={k: 2048 if k in CASES[:3] else 128
                                                         for k in CASES},
                           command_batches_checked=27,
                           samples=runs, medians=results), f, indent=2)
            f.write("\n")
    if options.require_faster and not evaluate(runs, platform.system()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()

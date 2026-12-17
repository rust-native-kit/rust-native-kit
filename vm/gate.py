"""Compare paired reader measurements, without imposing absolute machine timings."""
import argparse
from hashlib import sha256
import json
from math import isfinite
from pathlib import Path
from statistics import median

PAIRS = (("rnkit-optimized", "wasmi"), ("host-rnkit", "host-wasmi"))


def medians(samples):
    return {case: {p: median(s[case][p] for s in samples) for p in ("p50", "p95")}
            for case in samples[0]}


def evaluate(samples, label):
    for sample in samples:
        for name in sum(PAIRS, ()):
            low, high = sample[name]["p50"], sample[name]["p95"]
            if not 0 < low <= high or not isfinite(high):
                raise ValueError(f"{label} has an invalid {name} measurement")
        for kit, reference in PAIRS:
            if sample[kit].get("events") != sample[reference].get("events"):
                raise ValueError(f"{label} uses different batch sizes for {kit} and {reference}")
    results = medians(samples)
    passed = True
    for kit, reference in PAIRS:
        for p in ("p50", "p95"):
            a, b = results[kit][p], results[reference][p]
            wins = sum(row[kit][p] < row[reference][p] for row in samples)
            ok = a < b and wins > len(samples) // 2
            print(f"{label} {kit} {p} {a:.4f} vs {b:.4f} us  "
                  f"{wins}/{len(samples)} faster  {'PASS' if ok else 'FAIL'}")
            passed &= ok
    return passed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+", type=Path)
    options = parser.parse_args()
    guest = None
    passed = True
    for path in options.files:
        report = json.loads(path.read_text(encoding="utf-8"))
        digest = report.get("guest_sha256") or report["wasm_guest"][".wasm"]["sha256"]
        if len(bytes.fromhex(digest)) != sha256().digest_size or (guest and digest != guest):
            parser.error("all reports must use the same guest")
        guest = digest
        if (report["schema"] != 1 or report["command_batches_checked"] != 27
                or report["batches"] != 31 or len(report["samples"]) < 5):
            parser.error(f"{path} requires a verified reader and at least five runs")
        passed &= evaluate(report["samples"], path.stem)
    if not passed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

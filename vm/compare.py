"""Summarize paired operation TSVs produced with a single coverage fixture."""
import argparse
import csv
from collections import Counter, defaultdict
from pathlib import Path


def read(path):
    with path.open(encoding="utf-8-sig", newline="") as file:
        yield from csv.DictReader(file, delimiter="\t")


def write(path, records):
    with path.open("w", encoding="utf-8-sig", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=list(records[0]))
        writer.writeheader()
        writer.writerows(records)


def measure(path, count, minimum=256):
    batches = defaultdict(dict)
    for line in read(path):
        i, j, n, w, k = (int(line[key]) for key in
                         ("index", "round", "calls", "wasmi_ns", "rnkit_ns"))
        if (not 0 <= i < count or not 0 <= j < 21 or j in batches[i]
                or n < minimum or n % minimum or min(w, k) <= 0):
            raise ValueError(f"Invalid batch in {path} at {i}/{j}")
        batches[i][j] = (n, w, k)
    for i in range(count):
        rows = batches[i].values()
        if len(rows) != 21 or len({n for n, _, _ in rows}) != 1:
            raise ValueError(f"Expected 21 complete, equally sized pairs at {path}/{i}")
        n = batches[i][0][0]
        ref = sorted(w for _, w, _ in rows)
        kit = sorted(k for _, _, k in rows)
        faster = sum(k < w for _, w, k in rows)
        slower = sum(w < k for _, w, k in rows)
        # Nearest ranks of batch means, with symmetric criteria in either
        # direction. A mixed result can include a p50/p95 disagreement.
        verdict = "mixed"
        if faster >= 14 and kit[10] * 100 <= ref[10] * 95 and kit[19] <= ref[19]:
            verdict = "RNKit"
        if slower >= 14 and ref[10] * 100 <= kit[10] * 95 and ref[19] <= kit[19]:
            verdict = "wasmi"
        yield dict(calls=n, rnkit_p50_ns=round(kit[10]/n, 3),
                   wasmi_p50_ns=round(ref[10]/n, 3), rnkit_p95_ns=round(kit[19]/n, 3),
                   wasmi_p95_ns=round(ref[19]/n, 3), rnkit_wins=faster, wasmi_wins=slower,
                   ties=21-faster-slower, rnkit_over_wasmi=round(kit[10]/ref[10], 5),
                   verdict=verdict)


def compare(directory, paths, workloads=False):
    cases = list(read(directory / "cases.tsv"))
    common = set()
    if not workloads:
        common = {r["instruction"] for r in read(directory / "inventory.tsv")
                  if r["rnkit_compile"] == r["wasmi_compile"] == "true"
                  # Extension-only witnesses such as data.drop are checked
                  # separately and have no entry in the paired fixture.
                  and (r["proposal"] in {"mvp", "sign_extension", "saturating_float_to_int"}
                       or r["instruction"] in {"memory.copy", "memory.fill"})}
    if (not cases or (not workloads and not common)
            or len({r["name"] for r in cases}) != len(cases)
            or [int(r["index"]) for r in cases] != list(range(len(cases)))
            or not common.issubset(r["name"] for r in cases)):
        raise ValueError("Mismatched case list and inventory")
    if len(set(p.stem for p in paths)) != len(paths):
        raise ValueError("Name each environment's input file uniquely")
    for row in cases:
        name = row["name"]
        row["kind"] = ("operator" if name in common else
                       "repeat" if name.startswith("repeat_64/") else "workload")
    matrix = [dict(r) for r in cases]
    records, groups = [], []
    for path in paths:
        env = path.stem
        counts = defaultdict(Counter)
        for i, metrics in enumerate(measure(path, len(cases), 4 if workloads else 256)):
            row = cases[i]
            records.append(dict(environment=env, **row, **metrics))
            matrix[i][env + "_ratio"] = metrics["rnkit_over_wasmi"]
            matrix[i][env + "_verdict"] = metrics["verdict"]
            for category in ["all", row["category"]]:
                counts[row["kind"], category][metrics["verdict"]] += 1
        for (kind, category), c in counts.items():
            groups.append(dict(environment=env, kind=kind, category=category,
                               total=sum(c.values()), rnkit=c["RNKit"], mixed=c["mixed"],
                               wasmi=c["wasmi"]))
    write(directory / "comparison.csv", records)
    write(directory / "matrix.csv", matrix)
    write(directory / "categories.csv", groups)
    print(f"{len(cases)} cases, {len(paths)} environments, {21 * len(records)} pairs")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workloads", action="store_true",
                        help="standalone application cases with at least 4 calls per batch")
    parser.add_argument("directory", type=Path, help="directory containing cases.tsv and inventory.tsv")
    parser.add_argument("timings", type=Path, nargs="+", help="one environment.tsv per runner")
    args = parser.parse_args()
    compare(args.directory, args.timings, args.workloads)

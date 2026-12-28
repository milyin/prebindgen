"""Diagnostic only. Compare two entries calling the same Rust writer in one DSO."""
import csv
import json
import os
from pathlib import Path
import sys

from recover import CASES, HERE, ROUNDS, key, report, run, measure

ENTRIES = ("generated", "direct")
FILES = [*ENTRIES, "bindings.h", run.LIB]
CASES = CASES[:4]


def schedule():
    for r in range(ROUNDS):
        order = ENTRIES if r % 2 == 0 else ENTRIES[::-1]
        for case in CASES:
            for side in ("develop", "candidate"):
                for entry in order + order[::-1]:
                    yield r, case, side, entry


def collect(root, cpu):
    os.sched_setaffinity(0, {cpu})
    out = root / "probe"

    def hashes():
        return {side: run.hashes(out / side / name for name in FILES)
                for side in ("develop", "candidate")}

    artifacts = hashes()
    start = measure.stamp([f"cpu{cpu}"])
    with (out / "boundary.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("round,op,n,label,side,entry,calls,wall_ns,cpu_ns,sum".split(","))
        for r, case, side, entry in schedule():
            writer.writerow([r, *key(case), side, entry, *run.execute(out / side, entry, case, 18)])
    assert hashes() == artifacts
    info = dict(start=start, end=measure.stamp([f"cpu{cpu}"]), artifacts=artifacts, ms=18,
                raw=run.hashes([out / "boundary.csv"]))
    (out / "boundary.json").write_text(json.dumps(info, indent=2) + "\n")
    return out


def replay(out):
    info = json.loads((out / "boundary.json").read_text())
    assert info["raw"] == run.hashes([out / "boundary.csv"]) and info["ms"] == 18
    groups = {"develop": {}, "candidate": {}}
    with (out / "boundary.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "round,op,n,label,side,entry,calls,wall_ns,cpu_ns,sum".split(",")
        for r, case, side, entry in schedule():
            row = next(rows)
            assert row[:6] == [str(r), *key(case), side, entry]
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and checksum == 0
            groups[side].setdefault((case, r, entry), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    for side, samples in groups.items():
        print(side)
        for case in CASES:
            report(samples, case, *ENTRIES)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    replay(HERE / "results" if len(sys.argv) == 1 else collect(Path(sys.argv[1]).resolve(), int(sys.argv[2])))

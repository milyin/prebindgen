"""Interleave three frozen builds from the pinned storage runner, or audit their CSVs."""
import csv
from itertools import combinations, permutations
import json
import os
from pathlib import Path
import random
import sys
import tempfile

import run  # Pinned storage fixture on PYTHONPATH

REVISIONS = {
    "legacy": run.LEGACY,
    "develop": "af5fbe3ef23b89b59de469b3a6410d29d51dcdd1",
    "candidate": "d44ce9afb4f22ee9de496c041d8acca33c1e2cad",
}
ADJUSTED = {
    "Cargo.lock": "2abec44b72c65ec3d9b31a1c4982deca231ba943f6a4788952f09d90ede1f518",
    "Cargo.toml": "e3eb792a623396c3a977c82a8268ca3507c4af14d50a740df4cb5830eee0fbeb",
}
ROUNDS = 18
MS = 18


def schedule():
    rng = random.Random(999)
    orders = list(permutations(REVISIONS))
    for r in range(ROUNDS):
        order = orders[r % len(orders)]
        for case in rng.sample(run.CASES, len(run.CASES)):
            for slot, side in enumerate(order + order[::-1]):
                yield case, r, slot, side


def measure(out, base, candidate):
    dirs = {"legacy": base / "legacy", "develop": base / "develop",
            "candidate": candidate / "develop"}
    info, other = (json.loads((p / "provenance.json").read_text()) for p in (base, candidate))
    info["candidate"] = other.pop("develop")
    # Use one legacy artifact throughout. Independent builds can embed
    # different source locations, but must generate the same wrappers.
    repeat = other.pop("legacy")
    for name in ("bindings.rs", "bindings.h"):
        assert repeat["sha256"][name] == info["legacy"]["sha256"][name]
    assert other == {k: v for k, v in info.items() if k not in REVISIONS}
    assert info["develop"]["sha256"]["bindings.h"] == info["candidate"]["sha256"]["bindings.h"]
    info.update(rounds=ROUNDS, ms=MS, adjusted=ADJUSTED)
    out.mkdir()
    os.sched_setaffinity(0, {info["cpu"]})

    def check_builds():
        for side, path in dirs.items():
            if side != "legacy":
                src = path / "source"
                assert run.hashes([src / "Cargo.lock", src / "examples/perftest-c/Cargo.toml"]) == ADJUSTED
            frozen = info[side]["sha256"]
            assert run.hashes(path / name for name in frozen) == frozen
        assert run.hashes(run.HERE / name for name in info["fixture"]) == info["fixture"]

    check_builds()
    with (out / "counts.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,side,repeat,alloc,realloc,bytes,free".split(","))
        for side, path in dirs.items():
            run.execute(path, "time")  # Valgrind
            run.execute(path, "count")
            for case in run.CASES:
                for repeat in range(2):
                    writer.writerow([run.OPS[case[0]], *case[1:], side, repeat,
                                     *run.execute(path, "count", case)])
    with (out / "samples.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(","))
        for case, r, slot, side in schedule():
            writer.writerow([run.OPS[case[0]], *case[1:], r, slot, side,
                             *run.execute(dirs[side], "time", case, MS)])
    check_builds()
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")


def summarize(out):
    info = json.loads((out / "provenance.json").read_text())
    assert info["adjusted"] == ADJUSTED
    assert info["rounds"] == ROUNDS and info["ms"] == MS
    assert run.hashes(run.HERE / name for name in info["fixture"]) == info["fixture"]
    for side, revision in REVISIONS.items():
        assert info[side]["revision"] == revision
        for kind in ("generator", "library"):
            profile = info[side]["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
    counts = {}
    with (out / "counts.csv").open() as f:
        rows = csv.reader(f)
        next(rows)
        for side in REVISIONS:
            for case in run.CASES:
                for repeat in range(2):
                    row = next(rows)
                    assert row[:5] == [run.OPS[case[0]], *map(str, case[1:]), side, str(repeat)]
                    values = tuple(map(int, row[5:]))
                    assert len(values) == 4 and min(values) >= 0 and values[0] == values[3]
                    assert counts.setdefault((case, side), values) == values
        assert next(rows, None) is None
    assert counts[(4, 16, 0), "legacy"] == (2, 0, 1280, 2)
    times = {}
    with (out / "samples.csv").open() as f:
        rows = csv.reader(f)
        next(rows)
        for case, r, slot, side in schedule():
            row = next(rows)
            op, n, label = case
            assert row[:6] == [run.OPS[op], str(n), str(label), str(r), str(slot), side]
            calls, wall, cpu, total = map(int, row[6:])
            assert min(calls, wall, cpu) > 0
            expected = 7 if not op else sum(range(7, 7 + n)) if op in (2, 4) else 0
            assert total == calls * expected
            times.setdefault((case, r, side), []).append(wall / calls)
        assert next(rows, None) is None
    summary = {}
    with tempfile.TemporaryDirectory() as tmp:
        for pair in combinations(REVISIONS, 2):
            run.SIDES = pair
            samples = {case: [[times[case, r, s] for s in pair] for r in range(ROUNDS)]
                       for case in run.CASES}
            run.summarize(Path(tmp), samples, counts)
            summary[" to ".join(pair)] = json.loads((Path(tmp) / "summary.json").read_text())
    return json.dumps(summary, indent=2) + "\n"


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (2, 4):
        raise SystemExit("Use python3 -B compare.py RESULTS [BASE_RUN CANDIDATE_RUN]")
    dest = Path(sys.argv[1]).resolve()
    summary = dest / "summary.json"
    if len(sys.argv) == 4:
        measure(dest, *[Path(p).resolve() for p in sys.argv[2:]])
        summary.write_text(summarize(dest))
    else:
        assert summary.read_text() == summarize(dest)

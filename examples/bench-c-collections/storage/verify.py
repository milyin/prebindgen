"""Audit the recorded evidence without rebuilding the generators."""
import csv
import json
from pathlib import Path
import tempfile

from run import CASES, DEVELOP, HERE, LEGACY, OPS, SIDES, hashes, summarize


def read_rows(path, keys):
    rows = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            key = tuple(row[k] for k in keys)
            if key in rows:
                raise ValueError(f"duplicate {key}")
            rows[key] = row
    return rows


def verify(results):
    info = json.loads((results / "provenance.json").read_text())
    assert info["fixture"] == hashes(HERE / f for f in info["fixture"])
    verify_grid(results, info, DEVELOP, CASES, OPS, storage_sum)


def storage_sum(op, n, label):
    return 7 if op == 0 else sum(range(7, 7 + n)) if op in (2, 4) else 0


def verify_grid(results, info, revision, cases, ops, checksum):
    assert info["rounds"] == 16
    for side, rev in zip(SIDES, (LEGACY, revision)):
        assert info[side]["revision"] == rev
        for kind in ("generator", "library"):
            profile = info[side]["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]

    keys = ["op", "n", "label"]
    times = read_rows(results / "samples.csv", keys + ["round", "slot"])
    allocs = read_rows(results / "counts.csv", keys + ["side", "repeat"])
    samples, counts = {}, {}
    for case in cases:
        op, n, label = case
        key = ops[op], str(n), str(label)
        expected = checksum(*case)
        samples[case] = []
        for r in range(info["rounds"]):
            pair = [[], []]
            for slot, i in enumerate((0, 1, 1, 0) if r % 2 == 0 else (1, 0, 0, 1)):
                row = times.pop((*key, str(r), str(slot)))
                calls = int(row["calls"])
                assert row["side"] == SIDES[i] and calls > 0
                assert int(row["sum"]) == expected * calls
                assert min(int(row["wall_ns"]), int(row["cpu_ns"])) > 0
                pair[i].append(int(row["wall_ns"]) / calls)
            samples[case].append(pair)
        for side in SIDES:
            for repeat in ("0", "1"):
                row = allocs.pop((*key, side, repeat))
                values = tuple(int(row[k]) for k in ("alloc", "realloc", "bytes", "free"))
                assert values[0] == values[3] and min(values) >= 0
                assert counts.setdefault((case, side), values) == values
    assert not times and not allocs
    with tempfile.TemporaryDirectory() as tmp:
        summarize(Path(tmp), samples, counts)
        assert json.loads((Path(tmp) / "summary.json").read_text()) == json.loads(
            (results / "summary.json").read_text()
        )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("run with Python assertions enabled")
    verify(HERE / "results")

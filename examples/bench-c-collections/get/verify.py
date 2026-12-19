"""Recompute the evidence using the pinned fixture and three-way comparator."""
import csv
import importlib.util
import json
from pathlib import Path
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BENCH = HERE.parent
RESULTS = HERE / "results"
CANDIDATE = "062fbf94bbea36005d8ceb4dba08bc4e9ce4252c"
COMPARISON = "92058ed1cf960dbd0dcadb1bbdce8b241f361c8f"
PHASES = ("clone", "flatten", "unpack", "transfer", "release")


def check_phases():
    samples = {}
    counts = {}
    for kind, rounds in (("count", 2), ("time", 16)):
        with (RESULTS / f"phases-{kind}.csv").open() as f:
            rows = csv.DictReader(f)
            for r in range(rounds):
                for j in range(4):
                    k = (j + r) % 4
                    n = 1 if k < 2 else 16
                    labels = n * (k % 2)
                    block = int(n > 1)
                    expected = [
                        (2 * labels + block, 0, 37 * labels + block * n * 40, 0),
                        (0, 0, 0, block), (0, 0, 0, labels),
                        (labels, 0, 24 * labels, 0), (0, 0, 0, 2 * labels),
                    ]
                    for phase, budget in zip(PHASES, expected):
                        row = next(rows)
                        assert int(row["round"]) == r and int(row["n"]) == n
                        assert row["phase"] == phase and row["label"] == str(bool(labels)).lower()
                        assert int(row["ns"]) > 0
                        key = n, bool(labels), phase
                        actual = tuple(int(row[x]) for x in ("alloc", "realloc", "bytes", "free"))
                        if kind == "count":
                            assert int(row["calls"]) == 1024 and actual == budget
                            counts[key] = actual
                        else:
                            assert int(row["calls"]) == 131072 and not any(actual)
                            samples.setdefault(key, []).append(int(row["ns"]) / int(row["calls"]))
            assert next(rows, None) is None
    for key, times in samples.items():
        print(key, round(statistics.median(times), 2), counts[key])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions")
    sys.path.insert(0, str(BENCH / "storage"))
    import run
    spec = importlib.util.spec_from_file_location("storage_verify", run.HERE / "verify.py")
    audit = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(audit)
    info = json.loads((RESULTS / "provenance.json").read_text())
    for directory, side in (("base", "develop"), ("candidate", "candidate")):
        audit.DEVELOP = info[side]["revision"]
        audit.verify(RESULTS / directory)
        pair = json.loads((RESULTS / directory / "provenance.json").read_text())
        assert pair["develop"] == info[side]
        if side == "develop":
            assert pair["legacy"] == info["legacy"]
    assert info["candidate"]["revision"] == CANDIDATE
    # Feed the exact reviewed script to Python, substituting only the candidate pin.
    script = subprocess.check_output(
        ["git", "show", f"{COMPARISON}:examples/bench-c-collections/slice/compare.py"],
        cwd=HERE, text=True,
    ).replace("d44ce9afb4f22ee9de496c041d8acca33c1e2cad", CANDIDATE)
    subprocess.run([sys.executable, "-B", "-", RESULTS], input=script, text=True,
                   cwd=BENCH / "storage", check=True)
    check_phases()

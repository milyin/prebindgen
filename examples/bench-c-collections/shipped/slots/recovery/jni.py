"""Run the two storage controls from Controls.kt or replay their JVM batches."""
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[3] / "bench-jni-storage"))
from measure import FLAGS, schedule
from summarize import summarize

CASES = ("take-null", "read-null", "take-text", "read-text")
SIDES = {"A": "develop", "B": "candidate"}
HEADER = ["series", "round", "position", "build", "case", *(f"ns{i}" for i in range(1, 10))]


def measure(root, cpu):
    dirs = {s: root / "callbacks" / name / "source/target/release" for s, name in SIDES.items()}
    files = [root / "Writes.kt", root / "writes.jar", *(p / "libperftest_kotlin.so" for p in dirs.values())]

    def hashes():
        return {str(p.relative_to(root)): sha256(p.read_bytes()).hexdigest() for p in files}

    artifacts = hashes()
    for name, digest in artifacts.items():
        print(digest, name)
    flags = FLAGS.copy()
    flags[2] = cpu
    with (root / "jni.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(HEADER)
        for series, r, pos, side in schedule():
            result = subprocess.run([*flags, f"-Djava.library.path={dirs[side]}", "-cp",
                                     root / "writes.jar", "WritesKt", "time"],
                                    text=True, capture_output=True, check=True)
            lines = result.stdout.splitlines()
            assert not result.stderr and lines.pop() == "OK"
            batches = {case: [] for case in CASES}
            for line in lines:
                case, ns = line.split(",")
                batches[case].append(int(ns))
            for case, values in batches.items():
                assert len(values) == 9 and min(values) > 0
                writer.writerow([series, r, pos, side, case, *values])
    assert artifacts == hashes()


def replay(path):
    groups = {}
    with path.open() as f:
        rows = csv.reader(f)
        assert next(rows) == HEADER
        for series, r, pos, side in schedule():
            for case in CASES:
                row = next(rows)
                assert row[:5] == [str(series), str(r), str(pos), side, case]
                values = list(map(int, row[5:]))
                assert len(values) == 9 and min(values) > 0
                rounds = groups.setdefault((case, series), {})
                rounds.setdefault(r, []).append((side, median(values) / 16000))
        assert next(rows, None) is None
    for (case, series), rounds in groups.items():
        direction, cells = summarize(case, series, rounds, False)
        print("| " + " | ".join([*cells, direction]) + " |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    if len(sys.argv) == 1:
        replay(HERE / "results/jni.csv")
    else:
        root = Path(sys.argv[1]).resolve()
        measure(root, sys.argv[2])
        replay(root / "jni.csv")

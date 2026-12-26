"""Repeat the shared scalar read alone with the two scalar libraries."""
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess
import sys

from controls import FLAGS, HEADER, summarize
from measure import schedule


def run(root):
    def hashes():
        paths = [root / "shared.jar", root / "B/scalar/bench.jar",
                 *(root / s / "scalar/target/release/libcallback_bench.so" for s in "BD")]
        return [sha256(p.read_bytes()).hexdigest() for p in paths]

    def launch(side, mode):
        cmd = FLAGS + (["-Xcheck:jni"] if mode == "check" else [])
        cmd += [f"-Djava.library.path={side}/scalar/target/release",
                "-cp", "shared.jar:B/scalar/bench.jar", "SharedKt", mode]
        result = subprocess.run(cmd, cwd=root, capture_output=True, text=True, check=True)
        lines = result.stdout.splitlines()
        assert not result.stderr and lines.pop() == "OK"
        return list(map(int, lines))

    before = hashes()
    print(*before)
    for side in "BD":
        assert launch(side, "check") == []
    with (root / "shared.csv").open("x", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(HEADER)
        for series, r, pos, slot in schedule():
            if pos == 1:
                assert hashes() == before
            side = "B" if slot == "A" else "D"
            ns = launch(side, "time")
            assert len(ns) == 9 and min(ns) > 0
            writer.writerow([series, r, pos, side, "shared", 160000, *ns])
    assert hashes() == before


def report(path):
    groups = {}
    with path.open() as src:
        rows = csv.reader(src)
        assert next(rows) == HEADER
        for series, r, pos, slot in schedule():
            row = next(rows)
            side = "B" if slot == "A" else "D"
            assert row[:6] == list(map(str, (series, r, pos, side, "shared", 160000)))
            ns = list(map(int, row[6:]))
            assert len(ns) == 9 and min(ns) > 0
            groups.setdefault(series, {}).setdefault(r, []).append((slot, median(ns) / 160000))
        assert next(rows, None) is None
    print("| Case | Run | B ns | D ns | Change % [interval] | BD % | DB % | B repeat % | D repeat % |")
    print("| --- |" + " ---: |" * 8)
    for series, rounds in groups.items():
        _, cells = summarize("shared", series, rounds, False)
        print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        sys.exit("Supply the build directory to measure or the CSV to summarize")
    arg = Path(sys.argv[1])
    run(arg) if arg.is_dir() else report(arg)

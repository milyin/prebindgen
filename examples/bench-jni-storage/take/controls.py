"""Additional diagnostics on separately compiled callers. See README for the build."""
import argparse
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from measure import FLAGS
from summarize import summarize

CASES = ("take-null", "read-null", "take-text", "read-text", "echo", "shared")


HEADER = ["series", "round", "position", "build", "case", "calls",
          *(f"ns{i}" for i in range(1, 10))]


def schedule(sides):
    for series in (1, 2):
        for r in range(1, 17):
            first = sides if (r + series) % 2 == 0 else sides[::-1]
            order = first + first[::-1]
            for pos, side in enumerate(order, 1):
                yield series, r, pos, side


def run(root, sides):
    def hashes():
        return {p.relative_to(root): sha256(p.read_bytes()).hexdigest()
                for side in "ABD" for p in (root / side / "controls.jar",
                    root / side / "bench.jar", root / side / "target/release/libperftest_kotlin.so",
                    root / side / "scalar/bench.jar", root / side / "scalar/target/release/libcallback_bench.so")}

    def launch(side, mode):
        # C isolates the Kotlin change with unchanged native bytes.
        jar = "D" if side == "C" else side
        native = "B" if side == "C" else side
        args = FLAGS + (["-Xcheck:jni"] if mode == "check" else [])
        args += [f"-Djava.library.path={native}/target/release:{native}/scalar/target/release",
                 "-cp", f"{jar}/controls.jar:{jar}/bench.jar:{jar}/scalar/bench.jar", "ControlsKt", mode]
        out = subprocess.run(args, cwd=root, text=True, capture_output=True)
        if out.returncode or out.stderr:
            raise RuntimeError(out.stdout + out.stderr)
        return out.stdout.splitlines()

    artifacts = hashes()
    for path, digest in artifacts.items():
        print(digest, path)
    for side in sides:
        assert launch(side, "check") == ["OK"]
    with (root / "controls.csv").open("x", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(HEADER)
        for series, r, pos, side in schedule(sides):
            if pos == 1:
                assert hashes() == artifacts
                print(series, r, flush=True)
            samples = {case: [] for case in CASES}
            lines = launch(side, "time")
            assert lines[-1] == "OK"
            for line in lines[:-1]:
                case, ns = line.split(",")
                samples[case].append(int(ns))
            for case, ns in samples.items():
                assert len(ns) == 9 and min(ns) > 0
                writer.writerow([series, r, pos, side, case, count(case), *ns])
    assert hashes() == artifacts


def count(case):
    return 160000 if case in ("echo", "shared") else 16000


def report(path, sides):
    groups = {}
    with path.open() as src:
        rows = csv.reader(src)
        assert next(rows) == HEADER
        for series, r, pos, side in schedule(sides):
            for case in CASES:
                row = next(rows)
                assert row[:6] == list(map(str, (series, r, pos, side, case, count(case))))
                ns = list(map(int, row[6:]))
                assert len(ns) == 9 and min(ns) > 0
                groups.setdefault((case, series), {}).setdefault(r, []).append((side, median(ns) / count(case)))
        assert next(rows, None) is None
    pairs = ("BD", "AD") if sides == "ABD" else ("BC", "CD", "BD", "AD")
    for pair in pairs:
        print(f"\n### {pair[1]} vs {pair[0]}\n")
        first, second = pair
        print(f"| Case | Run | {first} ns | {second} ns | Change % [interval] | {pair} % | "
              f"{pair[::-1]} % | {first} repeat % | {second} repeat % |")
        print("| --- |" + " ---: |" * 8)
        for case in CASES:
            for series in (1, 2):
                rounds = {r: [("AB"[pair.index(s)], value) for s, value in launches if s in pair]
                          for r, launches in groups[case, series].items()}
                _, cells = summarize(case, series, rounds, False)
                print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--matched", action="store_true",
                        help="omit C when D's jars are incompatible with B's native library")
    parser.add_argument("path", type=Path, help="build directory to measure or CSV to summarize")
    args = parser.parse_args()
    if not __debug__:
        parser.error("checks require Python assertions")
    action = run if args.path.is_dir() else report
    action(args.path, "ABD" if args.matched else "ABCD")

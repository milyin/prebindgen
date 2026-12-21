"""Run and check the fixed storage comparison on Linux."""
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess
import sys

FLAGS = ["taskset", "-c", "4", "java", "-Xms256m", "-Xmx256m",
         "-XX:+UseG1GC", "-XX:ActiveProcessorCount=2", "-Xbatch"]
OPS = ("take", "get", "item", "slice", "vector", "batch")
CASES = {f"{op}-{label}": 16000 if op in OPS[:3] else 1000
         for label in ("null", "text") for op in OPS}
HEADER = ["series", "round", "position", "build", "case", "calls", "sink",
          *(f"ns{i}" for i in range(1, 10)), "median_ns_per_call"]
SINK = 19 * 2 * 2 * (16000 * 42 + 1000 * 16)


def schedule():
    for series in (1, 2):
        for r in range(1, 17):
            order = "ABBA" if (r + series) % 2 == 0 else "BAAB"
            for pos, side in enumerate(order, 1):
                yield series, r, pos, side


def identities(root):
    return {str(p.relative_to(root)): sha256(p.read_bytes()).hexdigest()
            for side in "AB" for name in ("bench.jar", "target/release/libperftest_kotlin.so")
            for p in [root / side / name]}


def launch(dest, mode):
    args = FLAGS + (["-Xcheck:jni"] if mode == "check" else [])
    args += ["-Djava.library.path=target/release", "-jar", "bench.jar", mode]
    result = subprocess.run(args, cwd=dest, text=True, capture_output=True)
    if result.returncode or result.stderr:
        raise RuntimeError(result.stdout + result.stderr)
    return result.stdout.splitlines()


def run(root):
    hashes = identities(root)
    for name, digest in hashes.items():
        print(digest, name)
    for side in "AB":
        assert launch(root / side, "check") == ["OK"]
        print(side, "checked JNI passed", flush=True)
    with (root / "results.csv").open("x", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(HEADER)
        for series, r, pos, side in schedule():
            if pos == 1:
                print("Series", series, "round", r, flush=True)
                assert hashes == identities(root)
            lines = iter(launch(root / side, "time"))
            samples = {case: [] for case in CASES}
            for i in range(9):
                for label in (("null", "text") if i % 2 == 0 else ("text", "null")):
                    for op in OPS:
                        case = f"{op}-{label}"
                        name, calls, ns = next(lines).split(",")
                        assert name == case and int(calls) == CASES[case] and int(ns) > 0
                        samples[case].append(int(ns))
            assert list(lines) == [f"sink,{SINK}"]
            for case, values in samples.items():
                calls = CASES[case]
                writer.writerow([series, r, pos, side, case, calls, SINK,
                                 *values, median(values) / calls])
            out.flush()
    assert hashes == identities(root)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        sys.exit("Run python3 measure.py BUILD_DIRECTORY with assertions enabled")
    run(Path(sys.argv[1]))

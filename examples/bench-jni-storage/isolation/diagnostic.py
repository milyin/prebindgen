"""Record packing, decoding and instrumented elapsed time in the same JVMs."""
from contextlib import ExitStack
import csv
from pathlib import Path
from statistics import median
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from measure import FLAGS, HEADER, identities, launch, schedule, workload


def sample(dest):
    args = FLAGS + ["-Djava.library.path=target/release", "-jar", "bench.jar", "batch"]
    result = subprocess.run(args, cwd=dest, capture_output=True, text=True, check=True)
    wall = iter(result.stdout.splitlines())
    stages = iter(result.stderr.splitlines())
    _, cases, sink = workload("batch")
    samples = {stage: {case: [] for case in cases} for stage in ("pack", "decode", "total")}
    for i in range(19):
        for label in (("null", "text") if i % 2 == 0 else ("text", "null")):
            case = f"batch-{label}"
            # Each clock reports once per 1,000 calls, including warmup.
            for stage in ("pack", "decode"):
                name, ns = next(stages).split(",")
                assert name == stage and int(ns) > 0
                if i >= 10:
                    samples[stage][case].append(int(ns))
            if i >= 10:
                name, calls, ns = next(wall).split(",")
                assert name == case and int(calls) == cases[case] and int(ns) > 0
                assert int(ns) >= samples["pack"][case][-1] + samples["decode"][case][-1]
                samples["total"][case].append(int(ns))
    assert not list(stages) and list(wall) == [f"sink,{sink}"]
    return samples


def run(root):
    hashes = identities(root)
    _, cases, sink = workload("batch")
    for side in "AB":
        assert launch(root / side, "check") == ["OK"]
        print(side, "checked JNI passed", flush=True)
    with ExitStack() as stack:
        writers = {}
        for stage in ("pack", "decode", "total"):
            out = stack.enter_context((root / f"{stage}.csv").open("x", newline=""))
            writers[stage] = csv.writer(out, lineterminator="\n")
            writers[stage].writerow(HEADER)
        for series, r, pos, side in schedule():
            if pos == 1:
                print("Series", series, "round", r, flush=True)
                assert hashes == identities(root)
            for stage, samples in sample(root / side).items():
                for case, values in samples.items():
                    calls = cases[case]
                    writers[stage].writerow([series, r, pos, side, case, calls, sink,
                                             *values, median(values) / calls])
    assert hashes == identities(root)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        sys.exit("Run python3 diagnostic.py PROBE_DIRECTORY with assertions enabled")
    run(Path(sys.argv[1]))

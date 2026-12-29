"""Measure the three single-get comparisons or replay all archived attempts."""
import argparse
import csv
from collections import Counter
from hashlib import sha256
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "release"))
import study
from study import hint
from compare import BENCH, LIB, measure, quiet, wait_idle
from loads import record

COMPARISONS = ("B-mixed", "B-get", "A-get")


def manifest(root):
    sums = study.manifest(root)
    previous = study.hashes(study.HERE)
    # The source paths can affect whole-library hashes. Require the previous
    # listings and checks, including all three linked JNI getters.
    inputs = {f"get/{side}/{name}" for side in "ABD" for name in ("Bench.kt", "bench.jar")}
    assert sums.keys() == previous.keys() | inputs | {"get/Get.kt", "get/checks.txt"}
    for name, digest in previous.items():
        if not name.endswith(".so"):
            assert sums[name] == digest, name
    assert sums["get/Get.kt"] == sha256((HERE / "Get.kt").read_bytes()).hexdigest()
    checks = "".join(f"get/{side}/check.log:OK\n" for side in "ABD").encode()
    assert (root / "get/checks.txt").read_bytes() == checks
    assert sums["get/checks.txt"] == sha256(checks).hexdigest()
    for name in ("Bench.kt", "bench.jar"):
        assert sums[f"get/B/{name}"] == sums[f"get/D/{name}"] != sums[f"get/A/{name}"]
        for side in "ABD":
            assert sums[f"get/{side}/{name}"] != sums[f"{side}/{name}"]
    return sums


def verify_files(root):
    subprocess.run(["sha256sum", "--quiet", "-c", "sha256.txt"], cwd=root, check=True)


def run(dest, sums):
    root = dest.parent
    base, mode, _ = dest.name.split("-")
    isolated = "get" if mode == "get" else None
    callers = root / "get" if isolated else root
    logs = dest / "logs"
    logs.mkdir(parents=True)
    for side, build in zip("AB", (base, "D")):
        (dest / side).symlink_to(callers / build)
        assert (dest / side / LIB).resolve() == root / build / LIB
    wait_idle(dest)
    with (dest / "load.csv").open("x") as samples:
        monitor = subprocess.Popen(["taskset", "-c", "2", "bash", BENCH / "layout/isolation/load.sh"],
                                   stdout=samples)
        measure.FLAGS.append(f"-Xlog:library=info:file={logs}/%p.log")
        try:
            measure.run(dest, isolated)
        finally:
            measure.FLAGS.pop()
            monitor.terminate()
            monitor.wait()
    verify_files(root)
    record(dest)
    hint.order(dest, sums)
    with (dest / "order.csv").open() as f:
        counts = Counter(row["build"] for row in csv.DictReader(f))
    with (dest / "loaded.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["build", "loads", "sha256"])
        for build in (base, "D"):
            writer.writerow([build, counts[build], sums[f"{build}/{LIB}"]])
    (dest / "complete").touch()


def attempts(root, sums, timing=False):
    found = set()
    for name in COMPARISONS:
        n = 1
        while True:
            dest = root / f"{name}-{n}"
            found.add(dest)
            if timing:
                if not dest.exists():
                    print(f"Starting {dest.name}", file=sys.stderr, flush=True)
                    run(dest, sums)
                assert (dest / "complete").is_file(), f"incomplete {dest.name}"
            hint.order(dest, sums)
            accepted = quiet(dest / "load.csv")
            yield dest, accepted
            if accepted:
                break
            n += 1
    assert set(root.glob("[AB]-*-*")) == found


def report(dest, accepted):
    control, mode, n = dest.name.split("-")
    isolated = "get" if mode == "get" else None
    file = "get.csv" if isolated else "results.csv"
    workload = "single reads alone" if isolated else "mixed"
    state = "" if accepted else " (excluded)"
    print(f"\n## [Hint vs {hint.CONTROLS[control]}, {workload} {n}](results/{dest.name}/{file}){state}\n")
    print("| Case | Batches | Series | Control ns | Hint ns | Change % [interval] | AB % | BA % | "
          "Control repeat % | Hint repeat % | Both windows |")
    print("| --- |" + " ---: |" * 9 + " --- |")
    groups = [hint.read(dest / file, late, isolated) for late in (False, True)]
    for op in measure.workload(isolated)[0]:
        for tag in ("null", "text"):
            case = f"{op}-{tag}"
            results = [hint.summarize(case, series, group[case, series], False)
                       for group in groups for series in (1, 2)]
            result = hint.verdict(results) if accepted else "excluded"
            for window, (_, cells) in zip(("1–9", "1–9", "3–9", "3–9"), results):
                print("| " + " | ".join([case, window, *cells[1:], result]) + " |")


def main(root, timing=False):
    if timing:
        verify_files(root)
    sums = manifest(root if timing else root.parent)
    runs = list(attempts(root, sums, timing))
    print("# Kotlin single reads with the inline label-first clone\n")
    print("A in each pair is the named control. B is the hint. Positive changes mean slower calls.")
    print("A direction requires agreement in both orders, series and windows. Repeats show median (maximum).\n")
    print("## Host activity\n")
    print("| Attempt | Decision | Preflight idle, host / 0 / 4 | UTC | Samples | Busy | Load, min / median / max | CPU 4 idle | CPU 0 idle | Loads |")
    print("| --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
    for dest, accepted in runs:
        hint.host(dest, accepted)
    print("\nLibrary loads in launch order for " + ", ".join(
        f"[{d.name}](results/{d.name}/order.csv)" for d, _ in runs) + ".")
    for dest, accepted in runs:
        report(dest, accepted)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--time", type=Path, metavar="OUT", help="time the frozen builds in OUT")
    args = parser.parse_args()
    main(args.time.resolve() if args.time else HERE / "results", args.time is not None)

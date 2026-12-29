"""Recheck both modern controls with the original Clone runner and estimator."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

from loads import HERE, LIB, expected, measure
from tables import attempts, host, read, read_writes, summarize

CONTROLS = {"B": "pinned develop", "A": "unhinted Clone"}


def manifest(root):
    lines = (root / "sha256.txt").read_text().splitlines()
    sums = {name: digest for digest, name in (line.split() for line in lines)}
    assert len(sums) == len(lines)
    for name in ("pins", "layout.csv"):
        assert sums[name] == sha256((root / name).read_bytes()).hexdigest()
        assert (root / name).read_bytes() == (HERE / name).read_bytes()
    for name in ("bench.jar", "writes.jar", "checks.jar", "smoke.jar", "Cargo.lock",
                 "dependencies.txt", "examples/perftest-kotlin/generated/bindings.rs",
                 "examples/perftest-c/generated/labelled.h", "examples/perftest-c/generated/labelled.rs"):
        assert len({sums[f"{side}/{name}"] for side in "ABD"}) == 1
    return sums


def order(dest, sums):
    with (dest / "order.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == ["mode", "series", "round", "position", "build", "sha256"]
        for launch in expected(dest.name[0]):
            assert next(rows) == [*map(str, launch), sums[f"{launch[-1]}/{LIB}"]]
        assert next(rows, None) is None


def verdict(results):
    directions = {direction for direction, _ in results}
    return directions.pop() if len(directions) == 1 and "?" not in directions else "unresolved"


def report(dest, accepted):
    control, mode, n = dest.name.split("-")
    file = {"slice": "slice.csv", "mixed": "results.csv", "writes": "writes.csv"}[mode]
    state = "" if accepted else " (excluded)"
    print(f"\n## [Hint vs {CONTROLS[control]}, {mode} {n}](results/{dest.name}/{file}){state}\n")
    print("| Case | Batches | Series | Control ns | Hint ns | Change % [interval] | AB % | BA % | "
          "Control repeat % | Hint repeat % | Both windows |")
    print("| --- |" + " ---: |" * 9 + " --- |")
    if mode == "writes":
        groups = [read_writes(dest / file, late) for late in (False, True)]
        ops = ("take", "read")
    else:
        isolated = "slice" if mode == "slice" else None
        groups = [read(dest / file, late, isolated) for late in (False, True)]
        ops = measure.workload(isolated)[0]
    for op in ops:
        for tag in ("null", "text"):
            case = f"{op}-{tag}"
            results = [summarize(case, series, group[case, series], False)
                       for group in groups for series in (1, 2)]
            result = verdict(results) if accepted else "excluded"
            for i, (_, cells) in enumerate(results):
                window = "1–9" if i < 2 else "3–9"
                print("| " + " | ".join([case, window, *cells[1:], result]) + " |")


def main(root):
    sums = manifest(root.parent if not (root / "sha256.txt").exists() else root)
    runs = list(attempts(root))
    print("# Kotlin storage with an inline row clone\n")
    print("In each pair A is the named control and B is the hint. Positive changes mean slower calls.")
    print("In writes, read means storagePutByRead. The last column requires agreement across all four rows.\n")
    print("## Host activity\n")
    print("| Attempt | Decision | Preflight idle, host / 0 / 4 | UTC | Samples | Busy | Load, min / median / max | CPU 4 idle | CPU 0 idle | Loads |")
    print("| --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
    for dest, accepted in runs:
        order(dest, sums)
        host(dest, accepted)
    print("\nLibrary loads in launch order for " + ", ".join(
        f"[{d.name}](results/{d.name}/order.csv)" for d, _ in runs) + ".")
    for dest, accepted in runs:
        report(dest, accepted)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "results")

"""Run five direct comparisons or replay their archived batches and JVM loads."""
import argparse
from hashlib import sha256
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "hint"))
import replay as hint
from compare import quiet, run
from loads import record

# Same runner and order as the hint comparison, without a develop-only slice repeat.
COMPARISONS = ("B-writes", "B-mixed", "A-slice", "A-writes", "A-mixed")
hint.CONTROLS["A"] = "0.5.1"


def hashes(root):
    lines = (root / "sha256.txt").read_text().splitlines()
    sums = {name: digest for digest, name in (line.split() for line in lines)}
    assert len(sums) == len(lines)
    return sums


def manifest(root):
    sums = hashes(root)
    for name in ("pins", "layout.csv", "entries.txt", "checks.txt"):
        assert sums[name] == sha256((root / name).read_bytes()).hexdigest()
    assert (root / "pins").read_bytes() == (HERE / "pins").read_bytes()
    assert (root / "layout.csv").read_bytes() == (HERE.parent / "jni/layout.csv").read_bytes()
    # Legacy has its own lock, generated API and callers. Both timed modern
    # jars must be the same ones used for the earlier write comparison.
    legacy = hashes(HERE.parent / "jni")
    modern = hashes(HERE.parent / "hint")
    for side in "ABD":
        for name in ("bench.jar", "writes.jar", "Cargo.lock", "dependencies.txt",
                     "Bench.kt", "Writes.kt", "Reuse.kt"):
            key = f"{side}/{name}"
            assert sums[key] == legacy[key]
        if side != "A":
            for name in ("bench.jar", "writes.jar", "examples/perftest-flat/src/labelled_storage.rs",
                         "examples/perftest-kotlin/generated/bindings.rs",
                         "examples/perftest-c/generated/labelled.h", "examples/perftest-c/generated/labelled.rs"):
                key = f"{side}/{name}"
                assert sums[key] == modern[key]
    return sums


def attempts(root, timing=False):
    found = set()
    for name in COMPARISONS:
        n = 1
        while True:
            dest = root / f"{name}-{n}"
            found.add(dest)
            if timing:
                if not dest.exists():
                    print(f"Starting {dest.name}", file=sys.stderr, flush=True)
                    run(root, name, n)
                assert (dest / "complete").is_file(), f"incomplete {dest.name}"
                record(dest)
            accepted = quiet(dest / "load.csv")
            yield dest, accepted
            if accepted:
                break
            n += 1
    assert set(root.glob("[AB]-*-*")) == found


def main(root, timing):
    if timing:
        subprocess.run(["sha256sum", "--quiet", "-c", "sha256.txt"], cwd=root, check=True)
    sums = manifest(root if (root / "sha256.txt").exists() else root.parent)
    runs = list(attempts(root, timing))
    print("# Kotlin storage with the hint against pinned develop and 0.5.1\n")
    print("In each pair A is the named control and B is the hint. Positive changes mean slower calls.")
    print("In writes, read means storagePutByRead. Both windows require agreement across all four rows.\n")
    print("## Host activity\n")
    print("| Attempt | Decision | Preflight idle, host / 0 / 4 | UTC | Samples | Busy | Load, min / median / max | CPU 4 idle | CPU 0 idle | Loads |")
    print("| --- | --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
    for dest, accepted in runs:
        hint.order(dest, sums)
        hint.host(dest, accepted)
    print("\nLibrary loads in launch order for " + ", ".join(
        f"[{d.name}](results/{d.name}/order.csv)" for d, _ in runs) + ".")
    for dest, accepted in runs:
        hint.report(dest, accepted)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--time", type=Path, metavar="OUT", help="run on the prepared builds in OUT")
    args = parser.parse_args()
    main(args.time.resolve() if args.time else HERE / "results", args.time is not None)

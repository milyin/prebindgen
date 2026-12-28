"""Compare the shipped retirement helper with both releases using the cleanup sampler."""
import argparse
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import reads
from reads import measure, run, series

FIX = "6ebce99084507b90754746e617f9065318938e0f"
HELPER = Path("examples/perftest-c/c/retire_labelled.h")


def configure():
    reads.configure()
    controls = run.SIDES
    series.SIDES["candidate"] = FIX
    run.SIDES = tuple(series.SIDES)
    # The candidate's conditional loop calls the shipped inline helper.
    reads.PAIRS = {
        f"{side}-{loop}": ((side, loop), ("candidate", "live" if loop == "live" else "conditional"))
        for side in controls for loop in reads.LOOPS
    }
    reads.PAIRS["same"] = (("candidate", "vacant"), ("candidate", "conditional"))
    reads.CASES = [(name, label) for name in reads.PAIRS for label in (0, 1)]
    run.OPS = tuple("storage_" + name for name in reads.PAIRS)
    series.INPUTS.extend([Path(__file__), run.ROOT / HELPER])


def add_candidate(root):
    lib = root / "callbacks/candidate"
    record = json.loads((lib / "info.json").read_text())
    assert record["revision"] == FIX
    assert record["sha256"] == run.hashes(lib / name for name in record["sha256"])
    assert (lib / "source/Cargo.lock").read_text() == measure.lockfile()
    measure.check_sources("candidate", FIX, lib)
    helper = lib / "source" / HELPER
    assert helper.read_bytes() == (run.ROOT / HELPER).read_bytes()

    dest = root / "candidate"
    dest.mkdir()
    for name in ("bindings.h", "bindings.rs", run.LIB):
        (dest / name).symlink_to(lib / name)
    (dest / "labelled.h").symlink_to("bindings.h")
    (dest / HELPER.name).symlink_to(helper)
    # Keep the original assertion sites, batch sizes and all other loops intact.
    source = dest / "reads.c"
    original = series.SOURCE.read_text()
    guard = "if (p->label) drop(p);"
    assert original.count(guard) == 1
    source.write_text(original.replace('#include "bindings.h"', '#include "retire_labelled.h"')
                      .replace(guard, "retire_labelled_row(p);"))
    for kind in ("time", "count"):
        measure.client(dest, "candidate", source, kind)
        run.execute(dest, kind)
    record["checks"] = measure.check_client(dest, "candidate", source)
    record["sha256"] = run.hashes(dest / name for name in series.ARTIFACTS)
    path = root / "build.json"
    info = json.loads(path.read_text())
    assert info["fixture"] == run.hashes(series.INPUTS)
    assert record["profiles"] == info["develop"]["profiles"]
    info["candidate"] = record
    out = root / "results"
    (out / "candidate.asm").write_text(reads.linked(dest, "candidate"))
    info["linked"] = run.hashes(out.glob("*.asm"))
    configure()
    info["fixture"] = run.hashes(series.INPUTS)
    path.write_text(json.dumps(info, indent=2) + "\n")


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path)
    mode.add_argument("--measure", type=Path)
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    measure.clean_environment()
    if args.build:
        root = args.build.resolve()
        reads.configure()
        measure.build(root, args.offline)
        reads.clients(root)
        lib = root / "callbacks/candidate"
        record = measure.compare.build(lib, "develop", FIX, args.offline)
        (lib / "info.json").write_text(json.dumps(record))
        add_candidate(root)
        return
    configure()
    if args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        reads.append(args.measure.resolve(), args.cpu)
        reads.replay(args.measure / "results", 1)
    else:
        reads.replay(HERE / "results")


if __name__ == "__main__":
    main()

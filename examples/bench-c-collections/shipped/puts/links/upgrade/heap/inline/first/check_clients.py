"""Run untimed C checks against the same modern libraries as the writes."""
import argparse
import os
from pathlib import Path

from campaign import LENGTHS, load, measure, run
from controls import CASES, SOURCES


def check(root, trial):
    measure.clean_environment()
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    sources = dict(SOURCES, reads=measure.HERE / "reads/reads.c")
    cases = CASES + [("reads", op, 1, label) for op in (2, 7) for label in (0, 1)]
    for n in LENGTHS:
        info = load(root / "results" / str(n) / "links.json")
        counts = {}
        for side in ("develop", trial):
            src = root / str(n) / side
            lib = src / run.LIB
            assert run.hashes([lib])[run.LIB] == info[side]["sha256"][run.LIB]
            for client, source in sources.items():
                dest = src / "checks" / client
                dest.mkdir(parents=True, exist_ok=True)
                for name in ("bindings.h", run.LIB):
                    if not (dest / name).exists():
                        (dest / name).symlink_to(src / name)
                    assert (dest / name).samefile(src / name)
                for kind in ("time", "count", "san"):
                    measure.client(dest, "develop", source, kind)
                    assert lib.samefile(run.output(dest / kind))
            for client, op, size, label in cases:
                case = (op, size, label)
                values = run.execute(src / "checks" / client, "count", case)
                assert counts.setdefault((client, case), values) == values
                alloc, realloc, requested, freed = values
                assert not realloc and alloc == freed
                if client in ("weighted", "ids"):
                    assert alloc == requested == 0
                if client == "reads":
                    assert alloc == 2 * label
            print(n, side, "optimized, ASan/UBSan, counters passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--trial", choices=("first", "extend"), default="first")
    args = parser.parse_args()
    check(args.root.resolve(), args.trial)

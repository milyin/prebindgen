"""Repeat the 18 ms window on the same binaries after host activity subsides."""
import argparse
import json
import os
from pathlib import Path

import measure
from measure import HERE, run


def load(root):
    return json.loads((root / "results/provenance.json").read_text())


def repeat(base, cpu):
    info = load(base)
    measure.frozen(base, info)
    dest = base / "repeat"
    dest.mkdir()
    for group in measure.CASES:
        (dest / group).symlink_to(base / group, target_is_directory=True)
    info["repeat"] = run.hashes([HERE / "repeat.py"])
    measure.sample(dest, info, cpu)


def audit(base):
    first, again = load(base), load(base / "repeat")
    assert again.pop("repeat") == run.hashes([HERE / "repeat.py"])
    for info in (first, again):
        del info["windows"], info["cpu"]
    assert first == again
    for group in measure.CASES:
        path = f"results/{group}-18/counts.csv"
        assert (base / path).read_bytes() == (base / "repeat" / path).read_bytes()
    measure.replay(base / "repeat/results")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", type=Path, help="directory containing a complete measure.py run")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    base = args.measure.resolve() if args.measure else HERE
    measure.replay(base / "results")
    measure.WINDOWS = (18,)
    if args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        measure.clean_environment()
        repeat(base, args.cpu)
    audit(base)

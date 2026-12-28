"""Repeat the full schedule on frozen binaries after other checks have finished."""
import argparse
import json
from pathlib import Path

import measure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, nargs="?", help="existing build from measure.py, omit to audit")
    args = parser.parse_args()
    base = args.out.resolve() if args.out else measure.HERE
    primary = base / "results"
    measure.audit(primary)
    info = json.loads((primary / "provenance.json").read_text())
    repeat = base / "repeat"
    if args.out:
        repeat.mkdir()
        builds = {}
        for side in measure.compare.REVISIONS:
            (repeat / side).symlink_to(base / side)
            builds[side] = info[side]
            frozen = builds[side]["sha256"]
            assert frozen == measure.run.hashes(base / side / name for name in frozen)
        measure.measure(repeat, info["cpu"], builds)
    results = repeat / "results"
    for file in ("provenance.json", "counts.csv"):
        assert (results / file).read_bytes() == (primary / file).read_bytes()
    measure.audit(results)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    main()

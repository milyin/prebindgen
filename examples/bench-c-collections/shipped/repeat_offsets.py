"""Replay all four series or repeat both after contention on the shared host."""
import argparse
import json
from pathlib import Path

import offsets
from offsets import HERE, load, measure, run


def identity(out):
    info = load(out / "first/provenance.json")
    del info["windows"]
    return info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--measure", type=Path, help="directory with both initial series")
    args = parser.parse_args()
    base = args.measure.resolve() if args.measure else HERE
    out = base / "offsets"
    for series in offsets.SERIES:
        offsets.replay(out, series)
    original = identity(out)
    repeat = out / "repeat"
    runner = run.hashes([Path(__file__)])
    if args.measure:
        measure.clean_environment()
        build = base / "callbacks"
        assert load(build / "build.json") == {k: v for k, v in original.items() if k != "cpu"}
        repeat.mkdir()
        (repeat / "runner.json").write_text(json.dumps(runner, indent=2) + "\n")
    assert load(repeat / "runner.json") == runner
    for series in offsets.SERIES:
        if args.measure:
            offsets.sample(build, repeat, series, original["cpu"])
        offsets.replay(repeat, series)
    assert identity(repeat) == original


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    main()

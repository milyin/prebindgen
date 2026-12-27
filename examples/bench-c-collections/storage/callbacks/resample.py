"""Repeat the full isolation matrix on frozen binaries after a change in host load."""
import argparse
import json
import os
from pathlib import Path

import isolate
from isolate import HERE, run


def repeat(root, cpu):
    info = isolate.load(root / "provenance.json")
    out = root / "repeat"
    out.mkdir()
    info.update(cpu=cpu, repeat=run.hashes([HERE / "resample.py"]))
    os.sched_setaffinity(0, {cpu})
    # Measure diagnostics first while the host is quiet.
    for name in ("controls", "aligned", "direct-aligned", "swapped", "original"):
        record = info["series"][name]
        folder = out / name
        folder.mkdir()
        for side in run.SIDES:
            (folder / side).symlink_to(root / name / side, target_is_directory=True)
        assert isolate.frozen(out, name) == record["sha256"]
        isolate.select(name)
        record["start"] = isolate.stamp()
        samples, counts = run.measure(folder, info["rounds"], info["ms"])
        record["end"] = isolate.stamp()
        run.summarize(folder, samples, counts)
        assert isolate.frozen(out, name) == record["sha256"]
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")


def audit(root):
    out = root / "repeat"
    first = isolate.load(root / "provenance.json")
    second = isolate.load(out / "provenance.json")
    assert second.pop("repeat") == run.hashes([HERE / "resample.py"])
    for info in (first, second):
        del info["cpu"]
        for record in info["series"].values():
            del record["start"], record["end"]
    assert first == second
    isolate.audit(out)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    run.OPS += ("storage_callback", "storage_callback_vec", "length", "direct")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", nargs="?", type=Path, help="compare.py output with isolation runs")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    base = args.base.resolve() / "isolation" if args.base else HERE / "isolation"
    isolate.audit(base)
    if args.base:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("choose an available --cpu")
        repeat(base, args.cpu)
    audit(base)

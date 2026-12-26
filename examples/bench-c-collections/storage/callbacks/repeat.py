"""Repeat the callback comparison with longer windows on the same frozen binaries."""
import json
import os
from pathlib import Path
import sys

from compare import FIXTURE, HERE, REVISION, checksum, run, verify

MS = 100


def repeat(base):
    out = base / "repeat"
    out.mkdir()
    info = json.loads((base / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(FIXTURE)
    os.sched_setaffinity(0, {info["cpu"]})
    for side in run.SIDES:
        (out / side).symlink_to(base / side, target_is_directory=True)

    def check_builds():
        for side in run.SIDES:
            frozen = info[side]["sha256"]
            assert frozen == run.hashes(base / side / f for f in frozen)

    check_builds()
    samples, counts = run.measure(out, info["rounds"], MS)
    check_builds()
    info.update(ms=MS, repeat=run.hashes([HERE / "repeat.py"]))
    (out / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    run.summarize(out, samples, counts)


def audit(base):
    out = base / "repeat"
    info = json.loads((base / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(FIXTURE)
    info.update(ms=MS, repeat=run.hashes([HERE / "repeat.py"]))
    assert info == json.loads((out / "provenance.json").read_text())
    assert (base / "counts.csv").read_bytes() == (out / "counts.csv").read_bytes()
    verify.verify_grid(out, info, info["develop"]["revision"], run.CASES, run.OPS, checksum)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    run.OPS += ("storage_callback", "storage_callback_vec")
    run.CASES = [(op, n, label) for op, n in ((5, 1), (6, 16)) for label in (0, 1)]
    if len(sys.argv) == 2:
        base = Path(sys.argv[1]).resolve()
        repeat(base)
    else:
        base = HERE / "results"
        assert json.loads((base / "provenance.json").read_text())["develop"]["revision"] == REVISION
    audit(base)

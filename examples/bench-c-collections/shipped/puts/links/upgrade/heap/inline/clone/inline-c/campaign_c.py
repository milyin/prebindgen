"""Use the archived read and write fixtures with one frozen set of releases."""
from pathlib import Path
import subprocess
import sys
from unittest.mock import patch

from build_c import HERE, HINT, candidate
import record_clone as record
import time_clone as writes
from record_clone import LENGTHS, load, measure, run, study, write

sys.path.insert(0, str(HERE.parent / "reads"))
import collect_reads as reads

# Keep the fixture's three side names. Here trial always means the hinted tree.
record.PINS["trial"] = writes.TIMED["trial"] = reads.PINS["trial"] = HINT
record.BUILD_INPUTS.append(HERE / "build_c.py")
extras = [Path(__file__), HERE / "layout.c", HERE / "write_count.c", HERE / "build_c.py"]
reads.FIXTURE.extend(extras)
writes.RECORD_INPUTS.extend(extras)
study.INPUTS.extend(extras)
original_symbols = reads.symbols


def symbols(lib, side):
    # Both modern links must have the direct getter path with no nested clone.
    if side != "legacy":
        assert "LabelledPayload$u20$as$u20$core..clone..Clone$GT$5clone17h" not in run.output("nm", lib)
        side = "develop"
    return original_symbols(lib, side)


def extra_checks(root, n):
    src = root / str(n)
    out = root / "checks" / str(n)
    out.mkdir(parents=True)
    data = dict(inputs=run.hashes(extras))
    for side in writes.TIMED:
        dest = out / side
        dest.mkdir()
        original = src / side
        for file in ("bindings.h", run.LIB):
            (dest / file).symlink_to(original / file)
        flags = [*run.FLAGS, "-I."]
        if side == "legacy":
            flags.append("-DLEGACY")
        subprocess.run(["cc", *flags, HERE / "layout.c", "-o", "layout"], cwd=dest, check=True)
        layout = list(map(int, run.output(dest / "layout").split()))
        assert layout == [40, 8, 0, 8, 16, 24, 32]
        check = data[side] = dict(layout=layout)
        for client, source in (("heap", writes.HEAP), ("control", study.DRIVER)):
            subprocess.run(["cc", *flags, *measure.SAN, "-DCOUNT", HERE / "write_count.c",
                            source, "-L.", "-lperftest_c", "-Wl,-rpath,$ORIGIN", "-ldl",
                            "-o", client], cwd=dest, check=True)
            run.execute(dest, client)
            cases = [(3, 0, 0), *study.CASES]
            public = src / client / "public" / side
            check[client] = dict(optimized=[run.execute(public, "count", c) for c in cases],
                                 sanitized=[run.execute(dest, client, c) for c in cases])
        check["sha256"] = run.hashes(dest.iterdir())
    write(root / "results" / str(n) / "checks.json", data)


def prepare(root, lengths=LENGTHS):
    for n in lengths:
        assert not any((root / group / str(n)).exists() for group in ("results", "reads"))
    # The earlier scripts run recording and preparation in separate interpreters.
    # Give each stage its own input list and use the hinted tree for recording.
    with (patch.object(record, "candidate", candidate),
          patch.object(record, "LENGTHS", lengths),
          patch.object(study, "INPUTS", writes.RECORD_INPUTS)):
        record.record(root)
    for n in lengths:
        with patch.object(reads, "symbols", symbols):
            reads.prepare(root, n)
        writes.prepare(root, n)
        extra_checks(root, n)

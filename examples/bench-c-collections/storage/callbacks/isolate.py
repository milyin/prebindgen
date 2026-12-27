"""Measure controls on compare.py builds, or replay the recorded 100 ms series."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time

import compare
import recheck
from compare import HERE, run, verify

REVISION = "e5a86a8d067db5a3644f2cb1c0eb6865cff29796"
ITEM, BATCH, LENGTH, DIRECT = range(5, 9)
SERIES = {
    "original": (ITEM, BATCH),
    "controls": (LENGTH, DIRECT),
    "aligned": (BATCH,),
    "direct-aligned": (DIRECT,),
    "swapped": (BATCH,),
}
INPUTS = [*compare.FIXTURE, HERE / "recheck.py", HERE / "isolate.py",
          HERE / "placement.h", HERE / "controls.patch"]


def select(name):
    run.CASES = [(op, 1 if op == ITEM else 16, label)
                 for op in SERIES[name] for label in (0, 1)]


def checksum(op, n, label):
    return n if op == LENGTH else compare.checksum(op, n, label)


def load(path):
    return json.loads(path.read_text())


def positions(original):
    offsets = {side: int(original[side]["batch"], 16) % 64 for side in run.SIDES}
    assert len(set(offsets.values())) == 2, "need different original batch offsets"
    aligned = dict.fromkeys(run.SIDES, 0)
    return {"controls": offsets, "aligned": aligned, "direct-aligned": aligned,
            "swapped": dict(zip(run.SIDES, reversed(list(offsets.values()))))}


def inspect(binary, controls):
    symbols = {}
    for symbol in (("batch", "length", "direct") if controls else ("batch", "item")):
        code = run.output("objdump", "-d", "--disassemble=" + symbol, binary)
        address = re.search(rf"^([0-9a-f]+) <{symbol}>:", code, re.M)
        assert address, symbol
        symbols[symbol] = hex(int(address[1], 16))
        if symbol == "batch":
            assert "$0x28," in code and "imul" in code and "call" in code
        if symbol == "direct":
            assert "<target>" in code and re.search(r"call\s+\*%\w+.*jne\s+.*<direct\+", code, re.S)
            assert "callback_vec" not in code
        if symbol == "length":
            assert "$0x10," in code and "ret" in code
    return symbols


def compile_pair(root, name, offsets):
    controls = DIRECT in SERIES[name]
    source = root / "controls.c" if controls else HERE / "dispatch.c"
    for side in run.SIDES:
        dest = root / name / side
        dest.mkdir(parents=True)
        for f in ("bindings.h", run.LIB):
            (dest / f).symlink_to(root.parent / side / f)
        for kind in ("time", "count"):
            flags = [*run.FLAGS, "-include", HERE / "placement.h", f"-DOFFSET={offsets[side]}"]
            if side == "legacy":
                flags.append("-DLEGACY")
            if kind == "count":
                # Keep the forced declaration of batch out of the counter translation unit.
                subprocess.run(["cc", *run.FLAGS, "-c", run.HERE / "counter.c"], cwd=dest, check=True)
                flags.extend(["-DCOUNT", "counter.o"])
            subprocess.run(["cc", *flags, source, "-I.", "-L.", "-lperftest_c",
                            "-Wl,-rpath,$ORIGIN", "-ldl", "-o", kind], cwd=dest, check=True)


def frozen(root, name):
    return {side: run.hashes(root / name / side / f for f in ("time", "count", run.LIB))
            for side in run.SIDES}


def stamp():
    return [time.strftime("%H:%M:%S", time.gmtime()), *os.getloadavg()]


def measure(base, cpu):
    select("original")
    compare.audit(base, REVISION)
    info = load(base / "provenance.json")
    root = base / "isolation"
    root.mkdir()
    original = root / "original"
    original.mkdir()
    for side in run.SIDES:
        (original / side).symlink_to(base / side, target_is_directory=True)
        expected = info[side]["sha256"]
        assert expected == run.hashes(base / side / f for f in expected)
    with (HERE / "controls.patch").open() as patch:
        subprocess.run(["patch", "-s", "-o", root / "controls.c", HERE / "dispatch.c"],
                       stdin=patch, check=True)
    info.update(cpu=cpu, ms=100, fixture=run.hashes(INPUTS), series={})
    check_inputs(info)
    for name in SERIES:
        if name != "original":
            offsets = positions(info["series"]["original"]["symbols"])[name]
            compile_pair(root, name, offsets)
        symbols = {side: inspect(root / name / side / "time", DIRECT in SERIES[name])
                   for side in run.SIDES}
        print(name, symbols, flush=True)
        info["series"][name] = dict(symbols=symbols, sha256=frozen(root, name))
        if name != "original":
            assert all(int(symbols[s]["batch"], 16) % 64 == offsets[s] for s in run.SIDES)

    os.sched_setaffinity(0, {cpu})
    for name, record in info["series"].items():
        select(name)
        record["start"] = stamp()
        samples, counts = run.measure(root / name, info["rounds"], info["ms"])
        record["end"] = stamp()
        run.summarize(root / name, samples, counts)
    for name, record in info["series"].items():
        assert record["sha256"] == frozen(root, name)
    (root / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")
    return root


def check_inputs(info):
    reference = load(HERE / "recheck/provenance.json")
    assert info["fixture"] == run.hashes(INPUTS)
    assert info["ms"] == 100 and info["flags"] == run.FLAGS
    for side in run.SIDES:
        for f in ("bindings.h", "bindings.rs"):
            assert info[side]["sha256"][f] == reference[side]["sha256"][f]


def audit(root):
    info = load(root / "provenance.json")
    check_inputs(info)
    assert set(info["series"]) == set(SERIES)
    original = info["series"]["original"]
    offsets = positions(original["symbols"])
    for side in run.SIDES:
        for f in ("time", "count", run.LIB):
            assert info[side]["sha256"][f] == original["sha256"][side][f]
    for name, record in info["series"].items():
        select(name)
        for side in run.SIDES:
            assert record["sha256"][side][run.LIB] == info[side]["sha256"][run.LIB]
            if name != "original":
                assert int(record["symbols"][side]["batch"], 16) % 64 == offsets[name][side]
        print(name, record["symbols"])
        folder = root / name
        verify.verify_grid(folder, info, REVISION, run.CASES, run.OPS, checksum)
        for row in load(folder / "summary.json").values():
            assert all(v == [0] * 4 for v in row["alloc_realloc_bytes_free"].values())
        recheck.by_order(folder)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    run.OPS += ("storage_callback", "storage_callback_vec", "length", "direct")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", nargs="?", type=Path, help="fresh compare.py output")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    if args.base and args.cpu not in os.sched_getaffinity(0):
        parser.error("choose an available --cpu")
    audit(measure(args.base.resolve(), args.cpu) if args.base else HERE / "isolation")

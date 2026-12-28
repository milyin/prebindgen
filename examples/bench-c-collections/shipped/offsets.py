"""Measure both matched batch offsets on shipped builds, or replay the archive."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import time

import measure
from measure import HERE, compare, recheck, run, verify
import isolate
from isolate import BATCH, DIRECT, ITEM, LENGTH, load

run.OPS += ("length", "direct")
INPUTS = [*measure.INPUTS, compare.HERE / "isolate.py", compare.HERE / "placement.h",
          compare.HERE / "controls.patch", HERE / "offsets.py"]
# Only batch moves. The length callback is a separate symbol, sampled once.
GROUPS = {
    "original": (ITEM, BATCH),
    "retained-48": (BATCH,),
    "direct-48": (DIRECT, LENGTH),
    "retained-0": (BATCH,),
    "direct-0": (DIRECT,),
}
SERIES = ("first", "second")


def select(group):
    run.CASES = [(op, 1 if op == ITEM else 16, label)
                 for op in GROUPS[group] for label in (0, 1)]


def compile_controls(base):
    # isolate.compile_pair expects the original releases one directory above.
    for offset in (48, 0):
        root = base / str(offset)
        root.mkdir()
        with (compare.HERE / "controls.patch").open() as patch:
            subprocess.run(["patch", "-s", "-o", root / "controls.c", compare.HERE / "dispatch.c"],
                           stdin=patch, check=True)
        for group, name in (("retained", "aligned"), ("direct", "direct-aligned")):
            isolate.compile_pair(root, name, dict.fromkeys(run.SIDES, offset))
            (root / name).rename(base / f"{group}-{offset}")


def binary_dir(base, group, side):
    return base / side if group == "original" else base / group / side


def inspect(dest, side, direct):
    binary = dest / "time"
    symbols = isolate.inspect(binary, direct)
    batch = int(symbols["batch"], 16)
    code = run.output("objdump", "-dw", "--disassemble=batch", binary)
    assert ("<string_len>" if side == "legacy" else "<labelled_string_len>") in code
    # Compare the optimized absent-label loop through the back edge, excluding
    # the ABI-specific prologue and the call displacement for present labels.
    loop = bytes.fromhex("".join(raw for pc, raw in re.findall(
        r"^\s*([0-9a-f]+):\s+((?:[0-9a-f]{2} )+)", code, re.M)
        if 0x3e <= int(pc, 16) - batch < 0x60))
    assert len(loop) == 34
    text = run.output("objdump", "-d", binary)
    func = "storage_callback_vec" if side == "legacy" else "labelled_storage_callback_vec"
    assert re.search(rf"call\s+\*.*<{func}>", text)
    if direct:
        caller = run.output("objdump", "-d", "--disassemble=direct", binary)
        call, = re.findall(r"^\s*([0-9a-f]+):.*call\s+\*%", caller, re.M)
        symbols["indirect_call"] = "0x" + call
    return dict(symbols=symbols, loop=loop.hex())


def prepare(base):
    info = dict(fixture=run.hashes(INPUTS), lock=run.hashes([base.parent / "develop.lock"]),
                rounds=16, ms=100, rustc=run.output("rustc", "-vV"), cargo=run.output("cargo", "-V"),
                cc=run.output("cc", "--version").splitlines()[0], flags=run.FLAGS,
                valgrind=run.output("valgrind", "--version"), sanitizers=measure.SAN,
                kernel=platform.release(), glibc=platform.libc_ver(), python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1],
                groups={})
    for side, rev in zip(run.SIDES, (run.LEGACY, measure.REV)):
        dest = base / side
        info[side] = load(dest / "info.json")
        assert info[side]["revision"] == rev
        hashes = info[side]["sha256"]
        assert hashes == run.hashes(dest / name for name in hashes)
        assert (dest / "source/Cargo.lock").read_text() == (
            measure.lockfile() if side == "develop" else compare.LOCKS[side].read_text())
        measure.check_sources(side, rev, dest)
    compile_controls(base)
    for group, ops in GROUPS.items():
        records = info["groups"][group] = {}
        for side in run.SIDES:
            dest = binary_dir(base, group, side)
            source = (base / group.split("-")[1] / "controls.c" if DIRECT in ops
                      else compare.HERE / "dispatch.c")
            record = records[side] = inspect(dest, side, DIRECT in ops)
            record["checks"] = measure.check_client(dest, side, source)
            record["sha256"] = run.hashes(dest / f for f in ("time", "count", "san", run.LIB))
            print(group, side, record["symbols"], flush=True)
    check_build(info)
    (base / "build.json").write_text(json.dumps(info, indent=2) + "\n")


def check_build(info):
    assert info["fixture"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": hashlib.sha256(measure.lockfile().encode()).hexdigest()}
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    assert info["ms"] == 100 and info["rounds"] == 16
    assert info["legacy"]["profiles"] == info["develop"]["profiles"]
    assert set(info["groups"]) == set(GROUPS)
    original = info["groups"]["original"]
    for side, rev, offset in zip(run.SIDES, (run.LEGACY, measure.REV), (48, 0)):
        assert info[side]["revision"] == rev
        hashes = info[side]["sha256"]
        for name, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, rev)):
            assert hashes[name] == hashlib.sha256(data).hexdigest()
        for name in ("time", "count", run.LIB):
            assert original[side]["sha256"][name] == hashes[name]
        for group, ops in GROUPS.items():
            record = info["groups"][group][side]
            assert record["sha256"][run.LIB] == hashes[run.LIB]
            assert record["checks"]["sanitizers"] == "passed"
            expected = offset if group == "original" else int(group.split("-")[1])
            assert int(record["symbols"]["batch"], 16) % 64 == expected
            assert len(bytes.fromhex(record["loop"])) == 34
            assert record["loop"] == original["legacy"]["loop"]
            if DIRECT in ops:
                for key in ("direct", "length", "indirect_call"):
                    assert record["symbols"][key] == info["groups"]["direct-48"][side]["symbols"][key]


def frozen(base, info):
    assert info["fixture"] == run.hashes(INPUTS)
    for group, records in info["groups"].items():
        for side, record in records.items():
            dest = binary_dir(base, group, side)
            hashes = record["sha256"]
            assert hashes == run.hashes(dest / name for name in hashes)
            assert (dest / run.LIB).samefile(base / side / run.LIB)


def busy(before, after, key):
    total, idle = before["ticks"][key]
    end, rest = after["ticks"][key]
    return 100 * (1 - (rest - idle) / (end - total))


def quiet_start(cpus):
    # Choose the start using host activity alone, before seeing timings.
    before = measure.stamp(cpus)
    while True:
        time.sleep(5)
        start = measure.stamp(cpus)
        if all(busy(before, start, key) < 10 for key in cpus):
            return before, start
        print("waiting for a quiet core", flush=True)
        before = start


def sample(base, out, series, cpu):
    info = load(base / "build.json")
    check_build(info)
    siblings = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings")
    mask = int(siblings.read_text().replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(mask.bit_length()) if mask & (1 << i)]
    os.sched_setaffinity(0, {cpu})
    assert os.sched_getaffinity(0) == {cpu}
    if series == "second":
        first = load(out / "first/provenance.json")
        assert cpu == first["cpu"] and set(first["windows"]) == set(GROUPS)
        assert info == {k: v for k, v in first.items() if k not in ("windows", "cpu")}
    info.update(cpu=cpu, windows={})
    for group in GROUPS:
        select(group)
        dest = out / series / group
        dest.mkdir(parents=True)
        for side in run.SIDES:
            (dest / side).symlink_to(binary_dir(base, group, side), target_is_directory=True)
        frozen(base, info)
        print(series, group, flush=True)
        before, start = quiet_start(cpus)
        samples, counts = run.measure(dest, info["rounds"], info["ms"])
        info["windows"][group] = dict(before=before, start=start, end=measure.stamp(cpus))
        frozen(base, info)
        run.summarize(dest, samples, counts)
        for side in run.SIDES:
            (dest / side).unlink()
        (dest.parent / "provenance.json").write_text(json.dumps(info, indent=2) + "\n")


def replay(out, series):
    info = load(out / series / "provenance.json")
    check_build(info)
    if series == "second":
        first = load(out / "first/provenance.json")
        assert {k: v for k, v in info.items() if k != "windows"} == {
            k: v for k, v in first.items() if k != "windows"}
    assert set(info["windows"]) == set(GROUPS)
    for group in GROUPS:
        select(group)
        folder = out / series / group
        clock = info["windows"][group]
        assert f"cpu{info['cpu']}" in clock["start"]["ticks"]
        print(series, group, clock["start"]["utc"], clock["end"]["utc"])
        for key in clock["start"]["ticks"]:
            prior = busy(clock["before"], clock["start"], key)
            assert prior < 10
            print(key, f"before {prior:.2f}%, during {busy(clock['start'], clock['end'], key):.2f}%")
        verify.verify_grid(folder, info, measure.REV, run.CASES, run.OPS, isolate.checksum)
        for row in load(folder / "summary.json").values():
            assert all(v == [0] * 4 for v in row["alloc_realloc_bytes_free"].values())
        recheck.by_order(folder)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--prepare", type=Path, help="directory built with measure.py --build")
    mode.add_argument("--measure", type=Path, help="prepared directory")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--series", choices=SERIES)
    args = parser.parse_args()
    measure.clean_environment()
    if args.prepare:
        prepare(args.prepare.resolve() / "callbacks")
    elif args.measure:
        if not args.series or args.cpu not in os.sched_getaffinity(0):
            parser.error("select --series and an available --cpu")
        root = args.measure.resolve()
        sample(root / "callbacks", root / "offsets", args.series, args.cpu)
        replay(root / "offsets", args.series)
    else:
        for name in SERIES:
            replay(HERE / "offsets", name)

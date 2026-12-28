"""Reproduce the shipped put comparison and vary only link order in the controls."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import series
from series import measure, run

measure.REV = "0e75640ca82dc30f20fcb882d5326319ac417ac7"
measure.INPUTS.append(Path(series.__file__))
PUT = run.OPS.index("storage_put_slice")
REGRESSIONS = {group: [case for case in cases if case[0] != PUT]
               for group, cases in measure.CASES.items()}
measure.CASES = {"storage": [case for case in run.CASES if case[0] == PUT]}
measure.WINDOWS = (100,)
CASES = [(PUT, 16, 0)]
ORDERS = [(32, 48), (32, 32), (48, 48), (48, 32)]


def relink(root):
    # Keep the ordinary link too. It must reproduce the archived release byte for byte.
    tools = root / "tools"
    tools.mkdir()
    (tools / "cc").symlink_to(HERE / "link.py")
    for side in run.SIDES:
        dest = root / "callbacks" / side
        project = dest / "source"
        env = dict(os.environ, REAL_CC=shutil.which("cc"), OUTPUT=str(root / "controls" / side),
                   PATH=str(tools) + os.pathsep + os.environ["PATH"])
        (project / "examples/perftest-c/src/lib.rs").touch()
        cmd = json.loads((dest / "info.json").read_text())["cargo"]
        subprocess.run(cmd, cwd=project, env=env, stdout=subprocess.DEVNULL, check=True)
        assert (project / "target/release" / run.LIB).read_bytes() == (dest / run.LIB).read_bytes()


def inspect(folder, side):
    symbols = run.output("nm", "-S", folder / run.LIB)
    wrapper = "storage_put_slice" if side == "legacy" else "labelled_storage_put_slice"

    def symbol(kind, pattern):
        match, = re.findall(rf"^(\w+) (\w+) {kind} ({pattern})$", symbols, re.M)
        return int(match[0], 16), int(match[1], 16), match[2]

    address, size, name = symbol("t", rf"_ZN13perftest_flat\w*\d{wrapper}17h\w+")
    # Keep branch distances, registers and opcodes. Ignore only the disp32
    # of RIP-relative references and direct calls outside the function.
    code = bytearray()
    for line in run.output("objdump", "-dw", "--disassemble=" + name, folder / run.LIB).splitlines():
        if not re.match(r"^\s*[0-9a-f]+:\t", line):
            continue
        _, raw, asm = line.split("\t", 2)
        insn = bytearray.fromhex(raw)
        if "(%rip)" in asm or insn[0] == 0xe8:
            insn[-4:] = bytes(4)
        code.extend(insn)
    assert len(code) == size
    return dict(wrapper=symbol("T", wrapper)[0], flat=address, size=size,
                normalized=hashlib.sha256(code).hexdigest(),
                sha256=run.hashes(folder / f for f in (run.LIB, "time", "count")))


def regressions(root, sample):
    info = series.load(root / "results")
    dest = root / "regressions"
    measure.CASES = REGRESSIONS
    measure.WINDOWS = (18,)
    if sample:
        series.load(root / "repeat/orders")
        dest.mkdir()
        for group in REGRESSIONS:
            (dest / group).symlink_to(root / group)
        measure.sample(dest, info, info["cpu"])
    archived = series.load(dest / "results")
    assert archived == dict(info, windows=archived["windows"])
    previous = series.load(root / "repeat/orders")["windows"]["48-32"]["end"]["utc"]
    for group in REGRESSIONS:
        name = f"{group}-18"
        window = archived["windows"][name]
        assert previous <= window["start"]["utc"] < window["end"]["utc"]
        previous = window["end"]["utc"]
        baseline = (measure.HERE / "results" / name / "counts.csv").read_text().splitlines()
        assert (dest / "results" / name / "counts.csv").read_text().splitlines() == [
            row for row in baseline if not row.startswith("storage_put_slice,")
        ]
    measure.replay(dest / "results")


def controls(root):
    assert len(series.series(root)) >= 2
    info = series.load(root / "results")
    measure.frozen(root, info)
    artifacts = {}
    paths = {}
    for side in run.SIDES:
        artifacts[side] = {"release": inspect(root / "storage" / side, side)}
        for i, offset in enumerate((32, 48)):
            folder = root / "controls" / side / str(i)
            for name in ("time", "count"):
                client = root / "storage" / side / name
                if not (folder / name).exists():
                    shutil.copy2(client, folder / name)
            paths[side, offset] = folder
            artifacts[side][str(offset)] = inspect(folder, side)
    output = root / "orders"
    if output.exists():
        output = root / "repeat/orders"
    output.mkdir(parents=True)
    cpu = info["cpu"]
    os.sched_setaffinity(0, {cpu})
    cpus = info["windows"]["storage-100"]["start"]["ticks"]
    record = dict(cpu=cpu, artifacts=artifacts, windows={},
                  scripts=run.hashes([HERE / "link.py", Path(__file__)]))
    check_layout(record, info)
    run.CASES = CASES
    for a, b in ORDERS:
        name = f"{a}-{b}"
        dest = output / name
        dest.mkdir()
        for side, offset in zip(run.SIDES, (a, b)):
            (dest / side).symlink_to(paths[side, offset])
        start = measure.stamp(cpus)
        samples, counts = run.measure(dest, 16, 100)
        record["windows"][name] = dict(start=start, end=measure.stamp(cpus))
        run.summarize(dest, samples, counts)
        for side, offset in zip(run.SIDES, (a, b)):
            assert inspect(dest / side, side) == artifacts[side][str(offset)]
            (dest / side).unlink()
        (output / "provenance.json").write_text(json.dumps(record, indent=2) + "\n")
    measure.frozen(root, info)


def check_layout(first, info):
    assert first["cpu"] == info["cpu"]
    assert first["scripts"] == run.hashes([HERE / "link.py", Path(__file__)])
    reference = first["artifacts"]["legacy"]["release"]
    for side, offset in zip(run.SIDES, (32, 48)):
        records = first["artifacts"][side]
        assert records["release"]["flat"] % 64 == offset
        assert records["32"]["wrapper"] == records["48"]["wrapper"]
        assert set(records) == {"release", "32", "48"}
        assert records["48"]["flat"] - records["32"]["flat"] == 16
        for key, entry in records.items():
            assert entry["normalized"] == reference["normalized"] and entry["size"] == reference["size"]
            for kind in ("time", "count", run.LIB):
                if kind != run.LIB or key == "release":
                    assert entry["sha256"][kind] == info[side]["storage"][kind]
            if key != "release":
                assert entry["flat"] % 64 == int(key)


def replay(root):
    assert len(series.series(root)) >= 2
    series.replay(root)
    info = series.load(root / "results")
    first = series.load(root / "orders")
    check_layout(first, info)
    counts = (root / "results/storage-100/counts.csv").read_text().splitlines()
    expected = [r for r in counts if r.startswith(("op,", "storage_put_slice,16,0,"))]
    run.CASES = CASES
    previous = series.load(series.series(root)[-1])["windows"]["storage-100"]["end"]["utc"]
    cpus = info["windows"]["storage-100"]["start"]["ticks"].keys()
    for folder in (root / "orders", root / "repeat/orders"):
        record = series.load(folder)
        assert record == dict(first, windows=record["windows"])
        assert list(record["windows"]) == [f"{a}-{b}" for a, b in ORDERS]
        for a, b in ORDERS:
            name = f"{a}-{b}"
            window = record["windows"][name]
            start, end = window["start"], window["end"]
            assert previous <= start["utc"] < end["utc"]
            previous = end["utc"]
            assert start["ticks"].keys() == end["ticks"].keys() == cpus
            print(name, start["utc"], end["utc"], start["load"], end["load"])
            for cpu, (total, idle) in start["ticks"].items():
                t, i = end["ticks"][cpu]
                print(cpu, f"{100 * (1 - (i - idle) / (t - total)):.2f}% busy")
            dest = folder / name
            assert (dest / "counts.csv").read_text().splitlines() == expected
            measure.verify.verify_grid(dest, info, measure.REV, CASES, run.OPS, measure.verify.storage_sum)
            measure.diagnostics(dest)
    regressions(root, False)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["build", "puts", "orders", "regressions", "replay"],
                        nargs="?", default="replay")
    parser.add_argument("root", type=Path, nargs="?")
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    if args.mode != "replay" and not args.root:
        parser.error("supply a build directory")
    root = args.root.resolve() if args.root else HERE
    measure.clean_environment()
    if args.mode == "build":
        measure.build(root, args.offline)
        relink(root)
    elif args.mode == "puts":
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        series.append(root, args.cpu)
        series.replay(root)
    elif args.mode == "orders":
        controls(root)
    elif args.mode == "regressions":
        regressions(root, True)
    else:
        replay(root)

"""Measure both retained batch subscribers on one pair of shipped libraries."""
import argparse
import json
import os
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "ids"))
import compare_ids
from compare_ids import measure, run, series

REV = "46fa9e5d95e5ee3bfb2bd6513cf2de3a5870399d"
CLIENTS = {"ids": "on_payload_vec", "weighted": "batch"}
SHARED = ("bindings.h", "bindings.rs", run.LIB)


def configure():
    compare_ids.configure()
    series.REV = measure.REV = REV
    series.SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
    series.INPUTS.append(Path(__file__))
    run.CASES = [case for case in run.CASES if case[1] == 16]


def binary_dir(root, client, side):
    # compare.build already linked dispatch.c here. series.clients adds
    # ids.c one level up with symlinks to the very same header and library.
    return (root if client == "ids" else root / "callbacks") / side


def instructions(binary, symbol):
    code = run.output("objdump", "-dw", "--disassemble=" + symbol, binary)
    body = re.search(rf"^[0-9a-f]+ <{symbol}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
    assert body, symbol
    return body[0].rstrip().splitlines()


def inspect(root, side):
    lib = root / side / run.LIB
    entry = ("labelled_" if side == "develop" else "") + "storage_callback_vec"
    symbols = run.output("nm", lib)
    (addr, name), = re.findall(rf"^(\w+) t (_ZN13perftest_flat\w*\d{entry}17h\w+)$", symbols, re.M)
    relocations = run.output("readelf", "-rW", lib)
    slot, = re.findall(rf"^(\w+)\s+\w+\s+R_X86_64_RELATIVE\s+{int(addr, 16):x}$", relocations, re.M)
    linked = dict(entry=instructions(lib, entry), dispatch=instructions(lib, name), got=hex(int(slot, 16)))
    first_call = next(line for line in linked["entry"] if "\tcall" in line)
    assert f"# {int(slot, 16):x} " in first_call
    for client, callback in CLIENTS.items():
        binary = binary_dir(root, client, side) / "time"
        assert re.search(rf"call\s+\*.*<{entry}>", run.output("objdump", "-d", binary))
        linked[client] = instructions(binary, callback)
    return linked


def prepare(root):
    source = root / "callbacks/develop/source"
    header, = source.glob("target/release/build/perftest-c-*/out/labelled.h")
    snapshots = sorted((source / "examples/perftest-c/generated").glob("*"))
    assert len(snapshots) == 6
    assert run.hashes(snapshots) == run.hashes(header.parent / f.name for f in snapshots)
    series.clients(root)
    path = root / "build.json"
    info = json.loads(path.read_text())
    info["generated"] = run.hashes(snapshots)
    info["binutils"] = run.output("objdump", "--version").splitlines()[0]
    info["ld"] = run.output("ld", "-v")
    for side in run.SIDES:
        record = info[side]
        weighted = binary_dir(root, "weighted", side)
        record["weighted_checks"] = measure.check_client(weighted, side, measure.compare.HERE / "dispatch.c")
        record["weighted"] = run.hashes(weighted / name for name in series.ARTIFACTS)
        record["linked"] = inspect(root, side)
        run.execute(weighted, "count")
        for client in CLIENTS:
            loaded_library(root, client, side)
    frozen(root, info)
    path.write_text(json.dumps(info, indent=2) + "\n")


def loaded_library(root, client, side):
    # The untimed optimized checks print the loaded library via dladdr.
    dest = binary_dir(root, client, side)
    loaded = Path(run.output(dest / "time"))
    assert loaded.samefile(root / side / run.LIB)
    return run.hashes([loaded])[run.LIB]


def frozen(root, info):
    series.frozen(root, info)
    for side in run.SIDES:
        weighted = binary_dir(root, "weighted", side)
        for name in SHARED:
            assert (root / side / name).samefile(weighted / name)
        assert info[side]["weighted"] == run.hashes(weighted / name for name in series.ARTIFACTS)


def quiet(cpus):
    while True:
        before = measure.stamp(cpus)["ticks"]
        time.sleep(5)
        after = measure.stamp(cpus)["ticks"]
        if any(after[c][1] - before[c][1] < .90 * (after[c][0] - before[c][0]) for c in cpus):
            continue
        for path in Path("/proc").glob("[0-9]*/comm"):
            try:
                if path.read_text().strip() in {"java", "cargo", "rustc", "cc1", "cc1plus", "ld"}:
                    break
            except (OSError, UnicodeError):
                continue
        else:
            return


def append(root, cpu):
    os.sched_setaffinity(0, {cpu})
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & (1 << i)]
    info = json.loads((root / "build.json").read_text())
    info["cpu"] = cpu
    out = root / "results"
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    windows = []
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == info
    window = {}
    for client in CLIENTS:
        folder = out / str(len(windows) + 1) / client
        folder.mkdir(parents=True)
        for side in run.SIDES:
            (folder / side).symlink_to(binary_dir(root, client, side))
        quiet(cpus)
        frozen(root, info)
        libraries = {side: loaded_library(root, client, side) for side in run.SIDES}
        assert libraries == {side: info[side]["sha256"][run.LIB] for side in run.SIDES}
        start = measure.stamp(cpus)
        samples, counts = run.measure(folder, info["rounds"], info["ms"])
        end = measure.stamp(cpus)
        frozen(root, info)
        for side in run.SIDES:
            (folder / side).unlink()
        run.summarize(folder, samples, counts)
        window[client] = dict(start=start, end=end, libraries=libraries, sha256=series.evidence(folder))
    windows.append(window)
    metadata.write_text(json.dumps(dict(info, windows=windows), indent=2) + "\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--build", type=Path, help="empty directory for matched release builds")
    mode.add_argument("--measure", type=Path, help="append one series to a previous build")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    configure()
    measure.clean_environment()
    if args.build:
        root = args.build.resolve()
        measure.build(root, args.offline)
        prepare(root)
    else:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(args.measure.resolve(), args.cpu)

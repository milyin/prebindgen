"""Add weighted subtotal clients and matched positions to a batches.py build."""
import argparse
import csv
import json
import os
from pathlib import Path
import random
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "batches"))
import batches
from batches import measure, run, series
import replay as paired

CALLBACKS = measure.compare.HERE
INPUTS = [HERE / "subtotal.patch", HERE / "audit.c", Path(__file__), CALLBACKS / "placement.h"]
POSITIONS = ("normal", "48", "0")
CLIENTS = {"A": "legacy", "B": "develop", "C": "legacy", "D": "develop"}
FILES = ("bindings.h", run.LIB, "time", "count", "san")


def folder(root, position, client):
    if position == "normal" and client in "AB":
        return root / "callbacks" / CLIENTS[client]
    return root / position / client


def compile_client(root, position, client, source):
    side = CLIENTS[client]
    dest = folder(root, position, client)
    original = root / "callbacks" / side
    if dest != original:
        dest.mkdir(parents=True)
        for name in ("bindings.h", run.LIB):
            (dest / name).symlink_to(original / name)
        if position != "normal":
            # Limit placement.h to this translation unit, excluding counter.c.
            (dest / "subscriber.c").symlink_to(source)
            (dest / "placement.h").symlink_to(CALLBACKS / "placement.h")
            source = dest / "placed.c"
            source.write_text(f'#define OFFSET {position}\n#include "placement.h"\n#include "subscriber.c"\n')
        for kind in ("time", "count"):
            measure.client(dest, side, source, kind)
    checks = measure.check_client(dest, side, source)
    run.execute(dest, "count")
    entry = ("labelled_" if side == "develop" else "") + "storage_callback_vec"
    assert re.search(rf"call\s+\*.*<{entry}>", run.output("objdump", "-d", dest / "time"))
    return dict(checks=checks, hashes=run.hashes(dest / n for n in FILES),
                batch=batches.instructions(dest / "time", "batch"))


def audit(root, client, source):
    side = CLIENTS[client]
    dest = root / "audit" / client
    dest.mkdir(parents=True)
    (dest / "subscriber.c").symlink_to(source)
    for name in ("bindings.h", run.LIB):
        (dest / name).symlink_to(root / "callbacks" / side / name)
    measure.client(dest, side, HERE / "audit.c", "time")
    assert Path(run.output(dest / "time")).samefile(dest / run.LIB)
    return dict(checks=measure.check_client(dest, side, HERE / "audit.c"),
                hashes=run.hashes(dest / n for n in FILES if n != "count"))


def prepare(root):
    info = json.loads((root / "build.json").read_text())
    paired.check_build(info)
    batches.frozen(root, info)
    original = CALLBACKS / "dispatch.c"
    subtotal = root / "subtotal.c"
    with (HERE / "subtotal.patch").open() as patch:
        subprocess.run(["patch", "-s", "--fuzz=0", "-o", subtotal, original], stdin=patch, check=True)
    info.update(inputs=run.hashes(INPUTS), audit={}, positions={p: {} for p in POSITIONS})
    for client in CLIENTS:
        source = original if client in "AB" else subtotal
        info["audit"][client] = audit(root, client, source)
        for position in POSITIONS:
            record = compile_client(root, position, client, source)
            info["positions"][position][client] = record
            pc = int(record["batch"][0].split()[0], 16)
            print(position, client, hex(pc), pc % 64, flush=True)
            if position != "normal":
                assert pc % 64 == int(position)
    frozen(root, info)
    (root / "subtotal.json").write_text(json.dumps(info, indent=2) + "\n")


def frozen(root, info):
    batches.frozen(root, info)
    assert info["inputs"] == run.hashes(INPUTS)
    for position in POSITIONS:
        for client, side in CLIENTS.items():
            dest = folder(root, position, client)
            assert (dest / run.LIB).samefile(root / side / run.LIB)
            assert (dest / "bindings.h").samefile(root / side / "bindings.h")
            assert run.hashes(dest / n for n in FILES) == info["positions"][position][client]["hashes"]


def schedule():
    # Projecting this palindrome onto any two clients in alphabetic order
    # gives eight ABBA and eight BAAB rounds, with equal mean slot per client.
    rng = random.Random(989)
    for r in range(16):
        order = "ABCD" if r % 2 == 0 else "DCBA"
        for case in rng.sample(run.CASES, len(run.CASES)):
            for slot, client in enumerate(order + order[::-1]):
                yield case, r, slot, client


def sample(dest, clients):
    with (dest / "counts.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("label,client,repeat,alloc,realloc,bytes,free".split(","))
        for client, path in clients.items():
            for case in run.CASES:
                for repeat in range(2):
                    values = run.execute(path, "count", case)
                    assert values == (0, 0, 0, 0)
                    writer.writerow([case[2], client, repeat, *values])
    with (dest / "samples.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("label,round,slot,client,calls,wall_ns,cpu_ns,sum".split(","))
        for case, r, slot, client in schedule():
            values = run.execute(clients[client], "time", case, 100)
            assert values[-1] == measure.compare.checksum(*case) * values[0]
            writer.writerow([case[2], r, slot, client, *values])
            if slot == 7:
                f.flush()


def append(root, cpu, position):
    os.sched_setaffinity(0, {cpu})
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & (1 << i)]
    info = json.loads((root / "subtotal.json").read_text())
    info["cpu"] = cpu
    out = root / "results"
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    windows = []
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == info
    dest = out / position / str(1 + sum(w["position"] == position for w in windows))
    clients = {c: folder(root, position, c) for c in CLIENTS}
    frozen(root, info)
    libraries = {}
    for c, path in clients.items():
        loaded = Path(run.output(path / "time"))
        assert loaded.samefile(path / run.LIB)
        libraries[c] = run.hashes([loaded])[run.LIB]
    batches.quiet(cpus)
    dest.mkdir(parents=True)
    start = measure.stamp(cpus)
    sample(dest, clients)
    end = measure.stamp(cpus)
    frozen(root, info)
    windows.append(dict(position=position, start=start, end=end, libraries=libraries,
                        sha256=run.hashes([dest / "samples.csv", dest / "counts.csv"])))
    metadata.write_text(json.dumps(dict(info, windows=windows), indent=2) + "\n")
    print(position, start, end, flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path, help="directory built with batches.py --build")
    parser.add_argument("--measure", choices=POSITIONS, help="append one series at this position")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    batches.configure()
    measure.clean_environment()
    if args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(args.build.resolve(), args.cpu, args.measure)
    else:
        prepare(args.build.resolve())

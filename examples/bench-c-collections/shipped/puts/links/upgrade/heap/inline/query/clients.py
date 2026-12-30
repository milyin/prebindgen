"""Check four original clients and sample them on the same pair of release files."""
import argparse
import csv
from itertools import product
import os
from pathlib import Path
import platform
import sys
import time

from release import HERE, INPUTS, LENGTHS, PINS, lockfile, measure, run, study, write
from integrated import CLIENTS as WRITERS, collect, diagnostics, heap_loops, inspect, load
from quiet import quiet

sys.path.append(str(measure.HERE / "batches"))
import batches

CLIENTS = (*WRITERS, *batches.CLIENTS)
FILES = [*INPUTS, Path(__file__), Path(batches.__file__)]
BATCHES = [(6, 16, label) for label in (0, 1)]


def directory(src, client, side):
    if client in WRITERS:
        return src / client / "public" / side
    return batches.binary_dir(src / "ids", client, side)


def prepare(root, n):
    src = root / str(n)
    out = root / "results" / str(n)
    out.mkdir(parents=True)
    info = load(root / "environment.json")
    assert info["inputs"] == run.hashes(INPUTS)
    assert (root / "develop.lock").read_text() == lockfile()
    info.update(inputs=run.hashes(FILES), lock=run.hashes([root / "develop.lock"]),
                flags=run.FLAGS, san=measure.SAN, cc=run.output("cc", "--version").splitlines()[0],
                ld=run.output("ld", "-v"), kernel=platform.release(), libc=platform.libc_ver(),
                python=platform.python_version(),
                model=run.output("grep", "-m1", "model name", "/proc/cpuinfo").split(": ")[1])
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    sources = {"heap": HERE.parents[1] / "heap.c", "ids": measure.HERE / "ids/ids.c",
               "weighted": measure.compare.HERE / "dispatch.c"}
    for side, pin in PINS.items():
        original = src / side
        record = info[side] = load(original / "info.json")
        assert record["revision"] == pin
        assert run.hashes(original / f for f in record["sha256"]) == record["sha256"]
        measure.check_sources(side, pin, original)
        lib = original / run.LIB
        assert "LLD 21.1.8" in run.output("readelf", "-p", ".comment", lib)
        record["linker"] = "LLD 21.1.8"
        (out / f"{side}.txt").write_text(inspect(lib, side))
        for client in CLIENTS:
            dest = directory(src, client, side)
            dest.mkdir(parents=True)
            for name in batches.SHARED:
                (dest / name).symlink_to(original / name)
            if client == "control":
                study.check(dest, side)
                record["ownership"] = collect.ownership(src / client, side)
                record["slice"] = diagnostics.inspect(dest, side, False)
            else:
                for kind in ("time", "count", "san"):
                    if client == "weighted" and kind != "san":
                        # compare.build has already linked these two programs.
                        (dest / kind).symlink_to(original / kind)
                    else:
                        measure.client(dest, side, sources[client], kind)
                    assert lib.samefile(run.output(dest / kind))
                if client == "heap":
                    record["heap_loop"] = heap_loops(dest / "time", side)
            record[client] = run.hashes(dest.iterdir())
        record["linked"] = batches.inspect(src / "ids", side)
    with (out / "checks.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["client", *study.COUNTS])
        for client in CLIENTS:
            frozen(src, client, info)
            for case, side, repeat in counts(client):
                values = run.execute(directory(src, client, side), "count", case)
                writer.writerow([client, *case[1:], side, repeat, *values])
            frozen(src, client, info)
    info["traces"] = run.hashes([*out.glob("*.txt"), out / "checks.csv"])
    write(out / "links.json", info)


def frozen(src, client, info):
    assert info["inputs"] == run.hashes(FILES)
    for side in PINS:
        dest = directory(src, client, side)
        assert info[side][client] == run.hashes(dest.iterdir())
        assert (dest / run.LIB).samefile(src / side / run.LIB)


def counts(client):
    if client in WRITERS:
        return study.counts()
    return product(BATCHES, PINS, range(2))


def schedule(client):
    for case, fields in study.schedule([]):
        yield (case if client in WRITERS else BATCHES[case[2]]), fields


def preflight(cpus):
    while True:
        before = measure.stamp(cpus)
        time.sleep(5)
        after = measure.stamp(cpus)
        if idle(before["ticks"], after["ticks"]):
            return before, after


def idle(before, after):
    return all(10 * (after[c][1] - i) > 9 * (after[c][0] - t) > 0
               for c, (t, i) in before.items())


def attempt(src, client, info, dest, cpus):
    frozen(src, client, info)
    dest.mkdir()
    with (dest / "counts.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(study.COUNTS)
        for case, side, repeat in counts(client):
            values = run.execute(directory(src, client, side), "count", case)
            writer.writerow([*case[1:], side, repeat, *values])
    with (dest / "samples.csv").open("x") as f, (dest / "host.csv").open("x") as host:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(study.HEADER)
        monitor = csv.writer(host, lineterminator="\n")
        monitor.writerow(["utc", "load1", "load5", "load15", *(k for c in cpus for k in (c, c + "_idle"))])

        def log():
            stamp = measure.stamp(cpus)
            monitor.writerow([stamp["utc"], *stamp["load"], *(v for c in cpus for v in stamp["ticks"][c])])
            host.flush()
            f.flush()

        for case, fields in schedule(client):
            _, slot, _, side, _, entry = fields
            if slot == 0:
                log()
            writer.writerow([*fields, *run.execute(directory(src, client, side), entry, case, 100)])
        log()
    frozen(src, client, info)


def sample(root, cpu):
    os.sched_setaffinity(0, {cpu})
    topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
    cpus = ["cpu" + i for i in topology.read_text().strip().split(",")]
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    for goal, n, client in product((1, 2), LENGTHS, CLIENTS):
        folder = root / "results" / str(n)
        group = folder / client
        group.mkdir(exist_ok=True)
        path = group / "provenance.json"
        data = dict(cpu=cpu, rounds=16, ms=100, links=run.hashes([folder / "links.json"]))
        windows = []
        if path.exists():
            previous = load(path)
            windows = previous.pop("windows")
            assert previous == data
            for i, window in enumerate(windows, 1):
                assert window["sha256"] == run.hashes((group / str(i)).iterdir())
        while sum(quiet(group / str(i + 1), cpu) for i in range(len(windows))) < goal:
            dest = group / str(len(windows) + 1)
            print(n, client, dest.name, flush=True)
            before, after = preflight(cpus)
            attempt(root / str(n), client, load(folder / "links.json"), dest, cpus)
            windows.append(dict(before=before, after=after, sha256=run.hashes(dest.iterdir())))
            write(path, dict(data, windows=windows))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    measure.clean_environment()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample"))
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = Path(os.environ["ROOT"]).resolve() / "run"
    if args.step == "prepare":
        for n in LENGTHS:
            prepare(root, n)
    else:
        sample(root, args.cpu)

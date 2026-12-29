"""Recheck reads, take and both callback clients against the frozen modern libraries."""
import argparse
import csv
import os
from pathlib import Path
import random

from sample import HERE, LENGTHS, load, measure, run, study, wait_quiet, write
import replay

SIDES = ("develop", "hint")
SOURCES = {"storage": study.DRIVER, "weighted": measure.compare.HERE / "dispatch.c",
           "ids": measure.HERE / "ids/ids.c"}
CASES = [(client, op, n, label)
         for client, ops in (("storage", [(1, 1), (2, 1), (4, 16)]),
                             ("weighted", [(5, 1), (6, 16)]), ("ids", [(5, 1), (6, 16)]))
         for op, n in ops for label in (0, 1)]
HEADER = "client,op,n,label,side".split(",")


def prepare(src, info):
    os.environ.update(ASAN_OPTIONS="detect_leaks=1", UBSAN_OPTIONS="halt_on_error=1")
    hashes = {}
    for client, source in SOURCES.items():
        hashes[client] = {}
        for side in SIDES:
            dest = src / "controls" / client / side
            dest.mkdir(parents=True)
            for name in ("bindings.h", run.LIB):
                (dest / name).symlink_to(src / side / name)
            for kind in ("time", "count", "san"):
                measure.client(dest, "develop", source, kind)
                assert (src / side / run.LIB).samefile(run.output(dest / kind))
            hashes[client][side] = run.hashes(dest.iterdir())
            assert hashes[client][side][run.LIB] == info[side]["sha256"][run.LIB]
            if client != "ids":
                group = "control" if client == "storage" else "sha256"
                assert hashes[client][side]["time"] == info[side][group]["time"]
        for kind in ("time", "count", "san"):
            assert hashes[client]["develop"][kind] == hashes[client]["hint"][kind]
    return hashes


def counts():
    for case in CASES:
        for side in SIDES:
            for repeat in range(2):
                yield *case, side, repeat


def schedule():
    rng = random.Random(989)
    for r in range(16):
        order = SIDES if r % 2 == 0 else SIDES[::-1]
        for case in rng.sample(CASES, len(CASES)):
            for slot, side in enumerate(order + order[::-1]):
                yield *case, side, r, slot


def record(root):
    for n in LENGTHS:
        src = root / str(n)
        dest = root / "checks" / str(n)
        dest.mkdir(parents=True)
        links = root / "results" / str(n) / "links.json"
        hashes = prepare(src, load(links))
        with (dest / "counts.csv").open("x") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow([*HEADER, "repeat", "alloc", "realloc", "bytes", "free"])
            for client, op, size, label, side, repeat in counts():
                result = run.execute(src / "controls" / client / side, "count", (op, size, label))
                writer.writerow([client, op, size, label, side, repeat, *result])
        write(dest / "checks.json", dict(inputs=run.hashes([Path(__file__), *SOURCES.values()]),
                                        hashes=hashes, links=run.hashes([links]),
                                        counts=run.hashes([dest / "counts.csv"])))


def verify(dest, links):
    info = load(dest / "checks.json")
    assert info["inputs"] == run.hashes([Path(__file__), *SOURCES.values()])
    assert info["links"] == run.hashes([links])
    assert info["counts"] == run.hashes([dest / "counts.csv"])
    builds = load(links)
    for client, hashes in info["hashes"].items():
        for side in SIDES:
            assert hashes[side][run.LIB] == builds[side]["sha256"][run.LIB]
            for kind in ("time", "count", "san"):
                assert hashes[side][kind] == hashes["develop"][kind]
    values = {}
    with (dest / "counts.csv").open() as f:
        rows = csv.DictReader(f)
        for client, op, size, label, side, repeat in counts():
            row = next(rows)
            key = (client, op, size, label)
            assert list(row.values())[:6] == list(map(str, (*key, side, repeat)))
            result = tuple(map(int, list(row.values())[6:]))
            assert values.setdefault(key, result) == result
            alloc, realloc, requested, freed = result
            assert alloc == freed and not realloc
            if client != "storage":
                assert alloc == requested == 0
        assert next(rows, None) is None
    return info


def sample(root, cpu):
    os.sched_setaffinity(0, {cpu})
    sibling, = set(Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")
                   .read_text().strip().split(",")) - {str(cpu)}
    cpus = [f"cpu{cpu}", f"cpu{sibling}"]
    for goal in (1, 2):
        for n in LENGTHS:
            dest = root / "checks" / str(n)
            info = verify(dest, root / "results" / str(n) / "links.json")
            src = root / str(n) / "controls"

            def frozen():
                for client, hashes in info["hashes"].items():
                    for side in SIDES:
                        assert hashes[side] == run.hashes((src / client / side).iterdir())

            path = dest / "series.json"
            attempts = load(path) if path.exists() else []
            while sum(eligible(item) for item in attempts) < goal:
                frozen()
                wait_quiet(cpu)
                file = dest / f"{len(attempts) + 1}.csv"
                start = measure.stamp(cpus)
                with file.open("x") as f:
                    writer = csv.writer(f, lineterminator="\n")
                    writer.writerow([*HEADER, "round", "slot", "calls", "wall_ns", "cpu_ns", "sum"])
                    for client, op, size, label, side, r, slot in schedule():
                        if slot == 0:
                            print(n, file.name, r, client, op, label, flush=True)
                        data = run.execute(src / client / side, "time", (op, size, label), 100)
                        writer.writerow([client, op, size, label, side, r, slot, *data])
                end = measure.stamp(cpus)
                frozen()
                attempts.append(dict(cpu=cpu, start=start, end=end, raw=run.hashes([file])))
                write(path, attempts)


def busy(item, core):
    total, idle = [b - a for a, b in zip(item["start"]["ticks"][core], item["end"]["ticks"][core])]
    assert 0 <= idle <= total and total > 0
    return 100 * (total - idle) / total


def eligible(item):
    sibling, = set(item["start"]["ticks"]) - {f'cpu{item["cpu"]}'}
    return busy(item, sibling) < 10


def audit(root, archive):
    print("# C controls on the same release links")
    print("\nA is develop and B adds the writer hint. Positive means slower on B.")
    for n in LENGTHS:
        dest = root / str(n)
        verify(dest, archive / str(n) / "links.json")
        path = dest / "series.json"
        if not path.exists():
            continue
        accepted = 0
        for index, item in enumerate(load(path), 1):
            file = dest / f"{index}.csv"
            assert accepted < 2 and item["raw"] == run.hashes([file])
            accepted += eligible(item)
            status = "quiet" if eligible(item) else "excluded"
            print(f"\n## {n} series {index} ({status})")
            activity = ", ".join(f"{c} {busy(item, c):.2f}% busy" for c in item["start"]["ticks"])
            print(f'\n{item["start"]["utc"]} to {item["end"]["utc"]}, {activity}')
            samples = {}
            with file.open() as f:
                rows = csv.DictReader(f)
                for client, op, size, label, side, r, slot in schedule():
                    row = list(next(rows).values())
                    case = op, size, label
                    assert row[:7] == list(map(str, (client, *case, side, r, slot)))
                    calls, wall, cpu, total = map(int, row[7:])
                    value = {"storage": measure.verify.storage_sum(*case),
                             "weighted": measure.compare.checksum(*case),
                             "ids": 55 if size == 1 else 120}[client]
                    assert min(calls, wall, cpu) > 0 and total == calls * value
                    samples.setdefault(client, {}).setdefault((case, r, side), []).append(
                        (wall / calls, cpu / calls))
                assert next(rows, None) is None
            replay.table()
            for client, *case in CASES:
                print(f"| {client} ", end="")
                study.recover.report(samples[client], tuple(case), *SIDES)
        assert accepted == 2


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample", "audit"))
    parser.add_argument("root", type=Path, nargs="?", default=HERE)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    if args.step == "prepare":
        record(root)
    elif args.step == "sample":
        sample(root, args.cpu)
    else:
        audit(root / "checks", root / "results")

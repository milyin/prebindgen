"""Measure normal calls and separate matched-offset probes, or replay the archive."""
import argparse
import csv
from hashlib import sha256
from itertools import product
import json
import os
from pathlib import Path
import random
import time

import prepare
from prepare import HERE, OFFSETS, measure, recover, run, series

INPUTS = [*series.INPUTS, Path(recover.__file__), HERE / "link.py", HERE / "prepare.py",
          Path(__file__), measure.HERE / "driver.c"]
PUT = run.OPS.index("storage_put_slice")
BATCH = run.OPS.index("storage_callback_vec")
PUBLIC = recover.CASES + list(product((PUT, BATCH), (16,), (0, 1)))
READ = recover.CASES[0]
ENTRIES = ("generated", "direct")
PROBES = list(product(run.SIDES, ENTRIES))
HEADER = "op,n,label,round,slot,side,entry,front,body,calls,wall_ns,cpu_ns,sum".split(",")
COUNTS = "op,n,label,side,repeat,alloc,realloc,bytes,free".split(",")


def client(root, case, side):
    group = {PUT: "storage", BATCH: "callbacks"}.get(case[0], "")
    return root / group / side


def schedule():
    # Keep the original eight-case shuffle. Run the two regression checks
    # after them in each round. Both entries share one writer per ABI and layout.
    rng = random.Random(989)
    for r in range(recover.ROUNDS):
        sides = run.SIDES if r % 2 == 0 else run.SIDES[::-1]
        for case in rng.sample(recover.CASES, len(recover.CASES)) + PUBLIC[len(recover.CASES):]:
            for slot, side in enumerate(sides + sides[::-1]):
                yield case, r, slot, side, "time", "", ""
    # Projecting this palindrome onto any two probe configurations gives
    # ABBA in even rounds and BAAB in odd rounds, including placement pairs.
    probes = list(product(OFFSETS, PROBES))
    for r in range(recover.ROUNDS):
        order = probes if r % 2 == 0 else probes[::-1]
        for slot, ((a, b), (side, entry)) in enumerate(order + order[::-1]):
            yield READ, r, slot, side, entry, a, b


def counts():
    return product(PUBLIC, run.SIDES, range(2))


def activity(cpus):
    stamp = measure.stamp(cpus)
    java = builds = 0
    for path in Path("/proc").glob("[0-9]*/comm"):
        try:
            name = path.read_text().strip()
        except (OSError, UnicodeError):
            continue
        java += name == "java"
        builds += name in ("cargo", "rustc", "cc1", "cc1plus", "ld")
    ticks = [value for cpu in cpus for value in stamp["ticks"][cpu]]
    return [stamp["utc"], *stamp["load"], *ticks, java, builds]


def collect(root, cpu):
    os.sched_setaffinity(0, {cpu})
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & 1 << i]
    out = root / "results"
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    info = json.loads((root / "build.json").read_text())
    info.update(cpu=cpu, sampler=run.hashes(INPUTS), links=prepare.artifacts(root))
    series.frozen(root, info)
    prepare.validate(info["links"], info)
    windows = []
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == info
    folder = out / str(len(windows) + 1)
    folder.mkdir()
    with (folder / "counts.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(COUNTS)
        for case, side, repeat in counts():
            row = run.execute(client(root, case, side), "count", case)
            writer.writerow([*recover.key(case), side, repeat, *row])
    window = {"start": measure.stamp(cpus)}
    with (folder / "host.csv").open("x") as host, (folder / "samples.csv").open("x") as f:
        monitor = csv.writer(host, lineterminator="\n")
        ticks = [field for name in cpus for field in (name, name + "_idle")]
        monitor.writerow(["utc", "load1", "load5", "load15", *ticks, "java", "build"])
        next_check = 0
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(HEADER)
        for case, r, slot, side, entry, a, b in schedule():
            if time.monotonic() >= next_check:
                monitor.writerow(activity(cpus))
                host.flush()
                next_check = time.monotonic() + 2
            if entry == "time":
                dest = client(root, case, side)
            else:
                if "probe" not in window:
                    window["probe"] = measure.stamp(cpus)
                dest = root / "probe" / side / f"{a}-{b}"
            if slot == 0:
                print(r, *recover.key(case), a, b, flush=True)
                f.flush()
            values = run.execute(dest, entry, case, recover.MS)
            writer.writerow([*recover.key(case), r, slot, side, entry, a, b, *values])
    window.update(end=measure.stamp(cpus), sha256=run.hashes(folder.glob("*.csv")))
    series.frozen(root, info)
    assert prepare.artifacts(root) == info["links"] and run.hashes(INPUTS) == info["sampler"]
    metadata.write_text(json.dumps(dict(info, windows=windows + [window]), indent=2) + "\n")


def budget(case):
    op, _, label = case
    if op == PUT:
        return 1 + 32 * label, 0, 640 + 592 * label, 1 + 32 * label
    if op == BATCH:
        return 0, 0, 0, 0
    write = int(run.OPS[op].startswith("storage_put"))
    return write + 2 * label, 0, 40 * write + 38 * label, write + 2 * label


def read(folder):
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == COUNTS
        for case, side, repeat in counts():
            assert next(rows) == [*recover.key(case), side, str(repeat), *map(str, budget(case))]
        assert next(rows, None) is None
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == HEADER
        for case, r, slot, side, entry, a, b in schedule():
            row = next(rows)
            assert row[:9] == [*recover.key(case), *map(str, (r, slot, side, entry, a, b))]
            calls, wall, cpu, checksum = map(int, row[9:])
            expected = measure.compare.checksum if case[0] == BATCH else series.checksum
            assert min(calls, wall, cpu) > 0 and checksum == calls * expected(*case)
            key = side if entry == "time" else (a, b, side, entry)
            samples.setdefault((case, r, key), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def table(title, probe=False):
    print(f"\n### {title}\n")
    if probe:
        print("| Comparison ", end="")
    print("| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | "
          "Noise % | CPU % | Off CPU p90 % | Clears |")
    if probe:
        print("|---", end="")
    print("|---|---|" + "---:|" * 9 + "---|")


def replay(out, minimum=2):
    info = json.loads((out / "provenance.json").read_text())
    assert info["sampler"] == run.hashes(INPUTS) and info["fixture"] == run.hashes(series.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["rounds"] == recover.ROUNDS and info["ms"] == recover.MS
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    assert len(info["windows"]) >= minimum
    prepare.validate(info["links"], info)
    for side, revision in series.SIDES.items():
        record = info[side]
        assert record["revision"] == revision and set(record["sha256"]) == set(series.ARTIFACTS)
        assert record["profiles"] == info["legacy"]["profiles"]
        for kind in ("generator", "library"):
            profile = record["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        assert record["checks"]["sanitizers"] == "passed"
        assert record["checks"]["valgrind"].startswith("total heap usage: ")
        for name, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, revision)):
            assert record["sha256"][name] == sha256(data).hexdigest()
    print("# Paired public and diagnostic calls")
    previous = ""
    for i, window in enumerate(info["windows"], 1):
        folder = out / str(i)
        assert window["sha256"] == run.hashes(folder.glob("*.csv"))
        print(f"\n## Series {i}\n")
        for start, end in [(window["start"], window["probe"]), (window["probe"], window["end"])]:
            assert previous <= start["utc"] < end["utc"]
            previous = end["utc"]
            assert f'cpu{info["cpu"]}' in start["ticks"]
            print(start["utc"], "to", end["utc"])
            for cpu, (total, idle) in start["ticks"].items():
                last, idle_end = end["ticks"][cpu]
                print(cpu, f"{100 * (1 - (idle_end - idle) / (last - total)):.2f}% busy")
        samples = read(folder)
        table("Normal releases, develop vs legacy")
        for case in PUBLIC:
            recover.report(samples, case, *run.SIDES)
        for a, b in OFFSETS:
            table(f"Entry {a}, writer {b} (offsets modulo 64)", probe=True)
            for x, y in ((0, 2), (1, 3), (0, 1), (2, 3)):
                print(f"| {' '.join(PROBES[y])} vs {' '.join(PROBES[x])} ", end="")
                recover.report(samples, READ, (a, b, *PROBES[x]), (a, b, *PROBES[y]))
        table("Placement, offset 32 vs 0 with the other offset fixed", probe=True)
        for side, entry in PROBES:
            for fixed in (0, 32):
                print(f"| {side} {entry}, entry moves, writer {fixed} ", end="")
                recover.report(samples, READ, (0, fixed, side, entry), (32, fixed, side, entry))
                print(f"| {side} {entry}, writer moves, entry {fixed} ", end="")
                recover.report(samples, READ, (fixed, 0, side, entry), (fixed, 32, side, entry))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path)
    mode.add_argument("--measure", type=Path)
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    measure.clean_environment()
    if args.build:
        prepare.build(args.build.resolve(), args.offline)
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        collect(args.measure.resolve(), args.cpu)
        replay(args.measure / "results", 1)
    else:
        replay(HERE / "results")

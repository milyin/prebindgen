"""Measure three normal links with one balanced schedule, or replay the archive."""
import argparse
import csv
from hashlib import sha256
from itertools import combinations
import json
import os
from pathlib import Path
import random
from statistics import median, quantiles
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import series
from series import measure, run

BASE = "9b9ef1b2681ec9aebc3374159a8f3d1971f325e8"
FIX = "32f968b004caccd28e6f88721f99b8f3b7d089c2"
PINS = dict(legacy=run.LEGACY, develop=BASE, candidate=FIX)
INPUTS = [*series.INPUTS, Path(__file__), HERE / "boundary.py", HERE / "boundary.sh",
          HERE / "check.sh", HERE / "jni.py", HERE.parents[3] / "bench-jni-storage/take/Controls.kt"]
run.OPS += series.OPS
CASES = [(run.OPS.index(op), 1, label) for op in series.OPS for label in (0, 1)]
ROUNDS = 16
MS = 100


def clients(root):
    # Both modern clients use the same lock and the labelled ABI.
    series.SIDES = PINS
    measure.compare.LOCKS["candidate"] = root / "develop.lock"
    series.clients(root)


def build(root, offline):
    measure.REV = BASE
    measure.build(root, offline)
    dest = root / "callbacks/candidate"
    record = measure.compare.build(dest, "develop", FIX, offline)
    (dest / "info.json").write_text(json.dumps(record))
    clients(root)


def schedule():
    rng = random.Random(989)
    for r in range(ROUNDS):
        order = list(PINS)
        if r % 2:
            order.reverse()
        for case in rng.sample(CASES, len(CASES)):
            for slot, side in enumerate(order + order[::-1]):
                yield case, r, slot, side


def counts():
    for side in PINS:
        for case in CASES:
            for repeat in range(2):
                yield case, side, repeat


def key(case):
    op, n, label = case
    return [run.OPS[op], str(n), str(label)]


def append(root, cpu):
    series.SIDES = PINS
    info = json.loads((root / "build.json").read_text())
    out = root / "results"
    out.mkdir(exist_ok=True)
    metadata = out / "provenance.json"
    info.update(cpu=cpu, sampler=run.hashes(INPUTS))
    windows = []
    if metadata.exists():
        previous = json.loads(metadata.read_text())
        windows = previous.pop("windows")
        assert previous == info
    folder = out / str(len(windows) + 1)
    folder.mkdir()
    series.frozen(root, info)
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & 1 << i]
    os.sched_setaffinity(0, {cpu})
    with (folder / "counts.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,side,repeat,alloc,realloc,bytes,free".split(","))
        for case, side, repeat in counts():
            writer.writerow([*key(case), side, repeat, *run.execute(root / side, "count", case)])
    start = measure.stamp(cpus)
    with (folder / "samples.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow("op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(","))
        for case, r, slot, side in schedule():
            if slot == 0:
                print(r, *key(case), flush=True)
            data = run.execute(root / side, "time", case, MS)
            writer.writerow([*key(case), r, slot, side, *data])
    end = measure.stamp(cpus)
    series.frozen(root, info)
    assert info["sampler"] == run.hashes(INPUTS)
    windows.append(dict(start=start, end=end, artifacts=series.artifacts(info),
                        sha256=run.hashes(folder.glob("*.csv"))))
    metadata.write_text(json.dumps(dict(info, windows=windows), indent=2) + "\n")


def read(folder):
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,side,repeat,alloc,realloc,bytes,free".split(",")
        for case, side, repeat in counts():
            row = next(rows)
            assert row[:5] == [*key(case), side, str(repeat)]
            put = int(key(case)[0].startswith("storage_put"))
            blocks = put + 2 * case[2]
            assert list(map(int, row[5:])) == [blocks, 0, 40 * put + 38 * case[2], blocks]
        assert next(rows, None) is None
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(",")
        for case, r, slot, side in schedule():
            row = next(rows)
            assert row[:6] == [*key(case), str(r), str(slot), side]
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and checksum == calls * series.checksum(*case)
            samples.setdefault((case, r, side), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def report(samples, case, a, b):
    changes, cpu, noise, off = [], [], [], []
    times = {a: [], b: []}
    for r in range(ROUNDS):
        for side in (a, b):
            (w1, c1), (w2, c2) = samples[case, r, side]
            noise.append(100 * abs(w2 / w1 - 1))
            off.extend([100 * (1 - c1 / w1), 100 * (1 - c2 / w2)])
            times[side].extend((w1, w2))
        for i, values in enumerate((changes, cpu)):
            first, second = [sum(x[i] for x in samples[case, r, side]) for side in (a, b)]
            values.append(100 * (second / first - 1))
    q1, change, q3 = quantiles(changes, n=4, method="inclusive")
    threshold = quantiles(noise, n=10, method="inclusive")[8]
    agree = sum(x * change > 0 for x in changes)
    clears = agree >= 14 and abs(change) > threshold
    print(f"| {key(case)[0][8:]} | {'text' if case[2] else 'null'} | "
          f"{median(times[a]):.2f} | {median(times[b]):.2f} | {change:+.2f} [{q1:+.2f}, {q3:+.2f}] | "
          f"{median(changes[::2]):+.2f} | {median(changes[1::2]):+.2f} | {agree} | {threshold:.2f} | "
          f"{median(cpu):+.2f} | {quantiles(off, n=10, method='inclusive')[8]:.2f} | "
          f"{'yes' if clears else 'no'} |")


def replay(out, minimum=2):
    series.SIDES = PINS
    info = json.loads((out / "provenance.json").read_text())
    assert info["sampler"] == run.hashes(INPUTS) and info["fixture"] == run.hashes(series.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["rounds"] == ROUNDS and info["ms"] == MS and len(info["windows"]) >= minimum
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    for side, rev in PINS.items():
        record = info[side]
        assert record["revision"] == rev and set(record["sha256"]) == set(series.ARTIFACTS)
        assert record["profiles"] == info["legacy"]["profiles"]
        for kind in ("generator", "library"):
            profile = record["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        assert record["checks"]["sanitizers"] == "passed"
        assert record["checks"]["valgrind"].startswith("total heap usage: ")
        for name, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, rev)):
            assert record["sha256"][name] == sha256(data).hexdigest()
    for artifact in ("bindings.h", "bindings.rs", "time", "count", "san"):
        assert info["develop"]["sha256"][artifact] == info["candidate"]["sha256"][artifact]
    print("# Paired public calls")
    previous = ""
    for i, window in enumerate(info["windows"], 1):
        folder = out / str(i)
        assert window["sha256"] == run.hashes(folder.glob("*.csv"))
        assert window["artifacts"] == series.artifacts(info)
        start, end = window["start"], window["end"]
        assert previous <= start["utc"] < end["utc"]
        previous = end["utc"]
        assert f'cpu{info["cpu"]}' in start["ticks"]
        print(f"\n## Series {i}\n\n{start['utc']} to {end['utc']}")
        for cpu, (total, idle) in start["ticks"].items():
            last, idle_end = end["ticks"][cpu]
            print(cpu, f"{100 * (1 - (idle_end - idle) / (last - total)):.2f}% busy")
        samples = read(folder)
        for a, b in combinations(PINS, 2):
            print(f"\n### {b} vs {a}\n")
            print("| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | "
                  "Noise % | CPU % | Off CPU p90 % | Clears |")
            print("|---|---|" + "---:|" * 9 + "---|")
            for case in CASES:
                report(samples, case, a, b)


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
        build(args.build.resolve(), args.offline)
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(args.measure.resolve(), args.cpu)
        replay(args.measure / "results", 1)
    else:
        replay(HERE / "results")

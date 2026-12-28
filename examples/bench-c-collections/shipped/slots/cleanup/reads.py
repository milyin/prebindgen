"""Build the two releases, append a balanced series or replay the recorded reads."""
import argparse
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import random
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import series
from series import measure, run
from recovery import recover

REV = "faf1ef8dcdf49fd95e03d55edc06d68f6cf2818e"
LOOPS = ("live", "vacant", "conditional")
# Each comparison has its own ABBA/BAAB launches, including the two
# within-release comparisons between loops in the same executable.
PAIRS = {loop: (("legacy", loop), ("develop", loop)) for loop in LOOPS}
for side in run.SIDES:
    PAIRS[side] = ((side, "conditional"), (side, "vacant"))
CASES = [(name, label) for name in PAIRS for label in (0, 1)]
TIMES = "comparison,label,round,slot,side,loop,calls,wall_ns,cpu_ns,sum".split(",")
COUNTS = "side,loop,label,repeat,alloc,realloc,bytes,free".split(",")


def configure():
    measure.REV = series.REV = REV
    series.SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
    series.SOURCE = HERE / "reads.c"
    series.INPUTS = [*measure.compare.FIXTURE, measure.compare.HERE / "recheck.py",
                     Path(measure.__file__), Path(series.__file__), Path(recover.__file__),
                     series.SOURCE, Path(__file__)]
    # recover.report uses the sampler's storage_* names and (op, size, label) keys.
    run.OPS = tuple("storage_" + name for name in PAIRS)


def linked(dest, side):
    prefix = "" if side == "legacy" else "labelled_"
    symbols = [prefix + "storage_get_into_" + kind for kind in ("init", "uninit")]
    symbols += ["string_drop", "payload_drop"] if not prefix else ["labelled_drop_payload"]
    # Follow the public entry points to the underlying Rust functions too.
    names = run.output("nm", dest / run.LIB).splitlines()
    symbols.extend(line.split()[-1] for line in names
                   if "perftest_flat" in line and "storage_get_into_" in line)
    lines = []
    for binary, names in (("time", LOOPS), (run.LIB, symbols)):
        lines.append(binary)
        for symbol in names:
            code = run.output("objdump", "-d", "--disassemble=" + symbol, dest / binary)
            match = re.search(rf"^[0-9a-f]+ <{re.escape(symbol)}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
            assert match, symbol
            lines.append("\n".join(line.rstrip() for line in match[0].splitlines()))
    return "\n\n".join(lines) + "\n"


def clients(root):
    series.clients(root)
    path = root / "build.json"
    info = json.loads(path.read_text())
    info["objdump"] = run.output("objdump", "--version").splitlines()[0]
    info["ld"] = run.output("ld", "-v")
    out = root / "results"
    out.mkdir()
    for side in run.SIDES:
        (out / f"{side}.asm").write_text(linked(root / side, side))
        run.execute(root / side, "time")
    info["linked"] = run.hashes(out.glob("*.asm"))
    path.write_text(json.dumps(info, indent=2) + "\n")


def schedule():
    rng = random.Random(989)
    for r in range(16):
        for name, label in rng.sample(CASES, len(CASES)):
            for slot, i in enumerate((0, 1, 1, 0) if r % 2 == 0 else (1, 0, 0, 1)):
                yield name, label, r, slot, *PAIRS[name][i]


def counts():
    for side in run.SIDES:
        for loop in LOOPS:
            for label in (0, 1):
                for repeat in range(2):
                    yield side, loop, label, repeat


def append(root, cpu):
    info = json.loads((root / "build.json").read_text())
    out = root / "results"
    meta = out / "provenance.json"
    windows = []
    if meta.exists():
        previous = json.loads(meta.read_text())
        windows = previous.pop("windows")
        assert previous == dict(info, cpu=cpu)
    series.frozen(root, info)
    folder = out / f"series-{len(windows) + 1}"
    folder.mkdir()
    mask = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings").read_text()
    bits = int(mask.replace(",", ""), 16)
    cpus = [f"cpu{i}" for i in range(bits.bit_length()) if bits & (1 << i)]
    os.sched_setaffinity(0, {cpu})
    with (folder / "counts.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(COUNTS)
        for side, loop, label, repeat in counts():
            values = run.execute(root / side, "count", (LOOPS.index(loop), 1, label))
            writer.writerow([side, loop, label, repeat, *values])
    start = measure.stamp(cpus)
    with (folder / "samples.csv").open("x") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(TIMES)
        for name, label, r, slot, side, loop in schedule():
            if slot == 0:
                print(r, name, label, flush=True)
            data = run.execute(root / side, "time", (LOOPS.index(loop), 1, label), info["ms"])
            writer.writerow([name, label, r, slot, side, loop, *data])
    end = measure.stamp(cpus)
    series.frozen(root, info)
    windows.append(dict(start=start, end=end, artifacts=series.artifacts(info),
                        sha256=run.hashes(folder.glob("*.csv"))))
    meta.write_text(json.dumps(dict(info, cpu=cpu, windows=windows), indent=2) + "\n")


def key(name, label):
    return list(PAIRS).index(name), 1, label


def read(folder):
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == COUNTS
        for side, loop, label, repeat in counts():
            row = next(rows)
            assert row[:4] == [side, loop, str(label), str(repeat)]
            assert list(map(int, row[4:])) == [2 * label, 0, 38 * label, 2 * label]
        assert next(rows, None) is None
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == TIMES
        for name, label, r, slot, side, loop in schedule():
            row = next(rows)
            assert row[:6] == [name, str(label), str(r), str(slot), side, loop]
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and checksum == 55 * calls
            samples.setdefault((key(name, label), r, (side, loop)), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def replay(out, minimum=2):
    info = json.loads((out / "provenance.json").read_text())
    assert info["fixture"] == run.hashes(series.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["linked"] == run.hashes(out / f"{side}.asm" for side in run.SIDES)
    assert info["rounds"] == 16 and info["ms"] == 100 and len(info["windows"]) >= minimum
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    for side, rev in series.SIDES.items():
        record = info[side]
        assert record["revision"] == rev and set(record["sha256"]) == set(series.ARTIFACTS)
        cargo = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
                 "--config", "profile.release.build-override.opt-level=3",
                 "--message-format=json-render-diagnostics"]
        assert record["cargo"] in (cargo, cargo + ["--offline"])
        assert record["profiles"] == info["legacy"]["profiles"]
        for kind in ("generator", "library"):
            profile = record["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        assert record["checks"]["sanitizers"] == "passed"
        assert record["checks"]["valgrind"].startswith("total heap usage: ")
        for name, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, rev)):
            assert record["sha256"][name] == sha256(data).hexdigest()
    previous = ""
    for i, window in enumerate(info["windows"], 1):
        folder = out / f"series-{i}"
        assert window["sha256"] == run.hashes(folder.glob("*.csv"))
        assert window["artifacts"] == series.artifacts(info)
        start, end = window["start"], window["end"]
        assert previous <= start["utc"] < end["utc"]
        previous = end["utc"]
        assert f'cpu{info["cpu"]}' in start["ticks"]
        print(f"## Series {i}\n\n{start['utc']} to {end['utc']}\n")
        for cpu, (total, idle) in start["ticks"].items():
            last, idle_end = end["ticks"][cpu]
            print(f"- {cpu} {100 * (1 - (idle_end - idle) / (last - total)):.2f}% busy")
        samples = read(folder)
        print("\n| Pair | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | "
              "Noise % | CPU % | Off CPU p90 % | Clears |")
        print("|---|---|" + "---:|" * 9 + "---|")
        for name, label in CASES:
            recover.report(samples, key(name, label), *PAIRS[name])
        if i < len(info["windows"]):
            print()


def main():
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path)
    mode.add_argument("--measure", type=Path)
    parser.add_argument("--cpu", type=int)
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()
    configure()
    measure.clean_environment()
    if args.build:
        root = args.build.resolve()
        measure.build(root, args.offline)
        clients(root)
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(args.measure.resolve(), args.cpu)
        replay(args.measure / "results", 1)
    else:
        replay(HERE / "results")


if __name__ == "__main__":
    main()

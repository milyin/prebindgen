"""Build the shipped releases, append a transfer series, or replay the archive."""
import argparse
import csv
import json
import os
from pathlib import Path
import random
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "slots"))
import series
from series import measure, run
from recovery import recover

REV = "a81657869c872d82773e7c46ae27c92fdf0f78d5"
measure.REV = series.REV = REV
series.SIDES = dict(zip(run.SIDES, (run.LEGACY, REV)))
series.SOURCE = HERE / "take.c"
series.INPUTS = [*measure.compare.FIXTURE, measure.compare.HERE / "recheck.py",
                 Path(measure.__file__), Path(series.__file__), Path(recover.__file__),
                 series.SOURCE, Path(__file__)]
run.OPS = ("unused", "storage_repeated", "storage_fresh")
run.CASES = [(op, 1, label) for op in (1, 2) for label in (0, 1)]


def linked(dest, side):
    prefix = "labelled_" if side == "develop" else ""
    symbols = [prefix + "storage_put_by_take", prefix + "string_new"]
    symbols.extend(line.split()[-1] for line in run.output("nm", dest / run.LIB).splitlines()
                   if "perftest_flat" in line and symbols[0] in line)
    lines = []
    for binary, names in (("time", ("repeated", "fresh")), (run.LIB, symbols)):
        lines.append(binary)
        for symbol in names:
            code = run.output("objdump", "-dw", "--disassemble=" + symbol, dest / binary)
            match = re.search(rf"^[0-9a-f]+ <{re.escape(symbol)}>:\n(?:[ \t]+[0-9a-f]+:.*\n?)+", code, re.M)
            assert match, symbol
            lines.append("\n".join(line.rstrip() for line in match[0].splitlines()))
    return "\n\n".join(lines) + "\n"


def clients(root):
    series.clients(root)
    path = root / "build.json"
    info = json.loads(path.read_text())
    out = root / "results"
    out.mkdir()
    for side in run.SIDES:
        run.execute(root / side, "time")
        (out / f"{side}.asm").write_text(linked(root / side, side))
    info["linked"] = run.hashes(out.glob("*.asm"))
    info["objdump"] = run.output("objdump", "--version").splitlines()[0]
    info["ld"] = run.output("ld", "-v")
    path.write_text(json.dumps(info, indent=2) + "\n")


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


def append(root, cpu):
    # As in slots/forwarding/quiet.py, defer launches but keep every observation.
    siblings = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings")
    bits = int(siblings.read_text().replace(",", ""), 16) & ~(1 << cpu)
    assert bits.bit_count() == 1
    cpus = [f"cpu{cpu}", f"cpu{bits.bit_length() - 1}"]
    execute = run.execute
    previous = activity(cpus)
    index = 0

    def launch(dest, kind, case=None, ms=0):
        nonlocal previous, index
        if kind != "time" or case is None:
            return execute(dest, kind, case, ms)
        before = activity(cpus)
        while True:
            total = before[6] - previous[6]
            busy = total - (before[7] - previous[7])
            if not any(before[-2:]) and 4 * busy <= total:
                break
            writer.writerow([index, "wait", *before])
            previous = before
            time.sleep(2)
            before = activity(cpus)
        writer.writerow([index, "start", *before])
        result = execute(dest, kind, case, ms)
        writer.writerow([index, "end", *activity(cpus)])
        log.flush()
        index += 1
        previous = before
        return result

    out = root / "results"
    meta = out / "provenance.json"
    n = len(json.loads(meta.read_text())["windows"]) + 1 if meta.exists() else 1
    host = out / f"host-{n}.csv"
    with host.open("x") as log:
        writer = csv.writer(log, lineterminator="\n")
        writer.writerow(["index", "event", "utc", "load1", "load5", "load15",
                         cpus[0], cpus[0] + "_idle", cpus[1], cpus[1] + "_idle", "java", "build"])
        run.execute = launch
        try:
            series.append(root, cpu)
        finally:
            run.execute = execute
    info = json.loads(meta.read_text())
    info["windows"][f"series-{n}"]["activity"] = run.hashes([host])
    meta.write_text(json.dumps(info, indent=2) + "\n")


def report_host(path, window, cpu):
    total = busy = waits = jobs = 0
    with path.open() as f:
        rows = csv.reader(f)
        header = next(rows)
        assert header[6] == f"cpu{cpu}" and {header[6], header[8]} == set(window["start"]["ticks"])
        for index in range(16 * 4 * len(run.CASES)):
            start = next(rows)
            while start[:2] == [str(index), "wait"]:
                waits += 1
                start = next(rows)
            end = next(rows)
            assert start[:2] == [str(index), "start"] and start[-2:] == ["0", "0"]
            assert end[:2] == [str(index), "end"]
            assert window["start"]["utc"] <= start[2] <= end[2] <= window["end"]["utc"]
            ticks, idle = (int(end[k]) - int(start[k]) for k in (8, 9))
            assert 0 <= idle <= ticks and ticks > 0
            total += ticks
            busy += ticks - idle
            jobs += end[-2:] != ["0", "0"]
        assert next(rows, None) is None
    print(f"{header[8]} {100 * busy / total:.2f}% busy during launches, "
          f"{waits} waits, {jobs} ends with Java or build activity\n")


def tables(out, minimum):
    series.replay(out, minimum)
    info = json.loads((out / "provenance.json").read_text())
    assert info["linked"] == run.hashes(out / f"{side}.asm" for side in run.SIDES)
    for side in run.SIDES:
        record = info[side]
        assert record["checks"]["valgrind"].startswith("total heap usage: ")
        cargo = ["cargo", "build", "--release", "--locked", "-p", "perftest-c",
                 "--config", "profile.release.build-override.opt-level=3",
                 "--message-format=json-render-diagnostics"]
        assert record["cargo"] in (cargo, cargo + ["--offline"])
    for i in range(1, len(info["windows"]) + 1):
        name = f"series-{i}"
        window = info["windows"][name]
        host = out / f"host-{i}.csv"
        assert window["activity"] == run.hashes([host])
        print(f"\n## Series {i}\n")
        report_host(host, window, info["cpu"])
        with (out / name / "counts.csv").open() as f:
            for row in csv.DictReader(f):
                expected = (3, 0, 78, 3) if int(row["label"]) else (1, 0, 40, 1)
                assert tuple(int(row[k]) for k in ("alloc", "realloc", "bytes", "free")) == expected
        samples = {}
        rng = random.Random(989)
        with (out / name / "samples.csv").open() as f:
            rows = csv.DictReader(f)
            for r in range(16):
                for case in rng.sample(run.CASES, len(run.CASES)):
                    for slot in range(4):
                        row = next(rows)
                        assert [row[k] for k in ("op", "n", "label")] == recover.key(case)
                        assert (int(row["round"]), int(row["slot"])) == (r, slot)
                        calls = int(row["calls"])
                        assert calls >= 2 and calls.bit_count() == 1
                        times = (int(row["wall_ns"]) / calls, int(row["cpu_ns"]) / calls)
                        samples.setdefault((case, r, row["side"]), []).append(times)
            assert next(rows, None) is None
        print("| Loop | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | "
              "Noise % | CPU % | Off CPU p90 % | Clears |")
        print("|---|---|" + "---:|" * 9 + "---|")
        for case in run.CASES:
            recover.report(samples, case, *run.SIDES)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable Python assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--build", type=Path)
    mode.add_argument("--measure", type=Path)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    measure.clean_environment()
    if args.build:
        root = args.build.resolve()
        measure.build(root, args.offline)
        clients(root)
    elif args.measure:
        if args.cpu not in os.sched_getaffinity(0):
            parser.error("select an available --cpu")
        append(args.measure.resolve(), args.cpu)
        tables(args.measure / "results", 1)
    else:
        tables(HERE / "results", 2)

"""Check archived links, prefix results, every timing attempt and the paired decisions."""
import argparse
import csv
from datetime import datetime
from hashlib import sha256
from pathlib import Path
import re

from two_rows import (BATCHES, CLIENTS, HERE, INPUTS, LENGTHS, PAIRS, PINS, PREFIX_RESULT,
                      QUERY, ZERO_COUNTS, counts, load, measure, quiet, run, schedule, source, study)
from clients import idle, lockfile
from audit_query import callback_code, instructions, normalize
from audit_integrated import direction, replay


def digest(data):
    return sha256(data).hexdigest()


def address(lines):
    pc = int(lines[0].split()[0], 16)
    return f"{pc:#x} ({pc % 64})"


def loop(lines, side, trial):
    body = list(instructions(lines))
    asm = [insn for _, insn in body]
    step = "50" if trial else "28"
    assert sum(bool(re.match(rf"add\s+\$0x{step},%r\w+", op)) for op in asm) == 1
    label_len = "string_len" if side == "legacy" else "labelled_string_len"
    assert sum(op.startswith("call") and op.endswith(f"<{label_len}>") for op in asm) == (3 if trial else 1)
    stores = [op for op in asm if re.match(r"(mov|add)\s+%\w+,0x18\(%r\w+\)$", op)]
    assert len(stores) == (4 if trial else 2)
    if trial:
        assert sum(bool(re.match(r"imul\s+", op)) for op in asm) == 4
    return len(normalize(body))


def links(folder, shared):
    n = int(folder.name)
    prior = load(QUERY / "results" / folder.name / "links.json")
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": digest(lockfile().encode())}
    assert info["cache"]["bytes"] == 92
    for key in ("jobs", "rustc", "cargo", "flags", "san"):
        assert info[key] == prior[key]
    for key in ("cache", "cc", "ld", "kernel", "libc", "python", "model"):
        assert shared.setdefault(key, info[key]) == info[key]
    assert set(info["builds"]) == set(PINS) and set(info["clients"]) == set(CLIENTS)
    print(f"\n## {n} source bytes")
    print("\n| Subscriber | Batch (mod 64) | Bytes | C entry (mod 64) | Rust dispatch (mod 64) |")
    print("|---|---:|---:|---:|---:|")
    for side, pin in PINS.items():
        build = info["builds"][side]
        baseline = prior[side]
        for key in ("revision", "cargo", "profiles", "linker"):
            assert build[key] == baseline[key]
        assert build["source_root"] == info["builds"]["legacy"]["source_root"]
        assert build["source_root"]["bytes"] == n
        for binding, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, pin)):
            assert build["sha256"][binding] == digest(data)
        if side == "develop":
            assert build["generated"] == baseline["generated"]
        callback_code(build["linked"], baseline["linked"])
        entry, helper = (address(build["linked"][key]) for key in ("entry", "dispatch"))
        for variant in ("original", "trial"):
            name = f"{side}-{variant}"
            trial = variant == "trial"
            record = info["clients"][name]
            assert set(record["hashes"]) == {"time", "count", "bindings.h", "bindings.rs", run.LIB}
            for key, value in record["hashes"].items():
                assert re.fullmatch("[0-9a-f]{64}", value)
                if key not in {"time", "count"} or not trial:
                    assert value == build["sha256"][key]
            assert record["prefix_source"] == digest(source(trial, prefixes=True).encode())
            assert set(record["checks"]) == {"time", "san", "count"}
            for kind, check in record["checks"].items():
                assert check["result"] == PREFIX_RESULT + (ZERO_COUNTS if kind == "count" else "")
                assert re.fullmatch("[0-9a-f]{64}", check["sha256"])
            body = record["batch"]
            if trial:
                assert record["trial_source"] == digest(source(trial).encode())
                code = normalize(instructions(body))
                assert shared.setdefault(name, code) == code
            else:
                assert body == build["linked"]["weighted"]
            size = loop(body, side, trial)
            print(f"| {name} | {address(body)} | {size} | {entry} | {helper} |")
    for side, build in info["builds"].items():
        print(f"\n{side} loaded SHA-256 `{build['sha256'][run.LIB]}`")


def read(dest, pair):
    with (dest / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == study.COUNTS
        for case, client, repeat in counts(pair):
            expected = (*case[1:], client, repeat, 0, 0, 0, 0)
            assert next(rows) == list(map(str, expected))
        assert next(rows, None) is None
    samples = {}
    with (dest / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == study.HEADER
        for case, fields in schedule(pair):
            row = next(rows)
            assert row[:6] == list(map(str, fields))
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and calls.bit_count() == 1
            assert checksum == calls * (4080 if case[2] else 2312)
            samples.setdefault((case, fields[0], fields[3]), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def verdict(samples, case, pair):
    changes, repeats = [], []
    for r in range(16):
        a, b = [[wall for wall, _ in samples[case, r, name]] for name in pair]
        changes.append(100 * (sum(b) / sum(a) - 1))
        repeats.extend(100 * abs(y / x - 1) for x, y in (a, b))
    return direction(changes, repeats)


def activity(dest, window, cpu, shared, intervals):
    before, after = window["before"], window["after"]
    with (dest / "host.csv").open() as f:
        rows = list(csv.DictReader(f))
    cpus = {key for key in rows[0] if re.fullmatch("cpu[0-9]+", key)}
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    assert cpus == before["ticks"].keys() == after["ticks"].keys()
    assert shared.setdefault("cpus", cpus) == cpus
    elapsed = datetime.fromisoformat(after["utc"]) - datetime.fromisoformat(before["utc"])
    assert elapsed.total_seconds() >= 5 and idle(before["ticks"], after["ticks"])
    for key in cpus:
        ticks = [before["ticks"][key], after["ticks"][key],
                 *[(int(row[key]), int(row[key + "_idle"])) for row in rows]]
        assert all(0 <= y - x <= b - a for (a, x), (b, y) in zip(ticks, ticks[1:]))
    start, end = replay.activity(dest, cpu, [])
    assert before["utc"] < after["utc"] <= start < end
    intervals.append((before["utc"], end))


def series(folder, name, shared, intervals, partial):
    group = folder / name
    meta = load(group / "provenance.json")
    windows = meta.pop("windows")
    cpu = shared.setdefault("cpu", meta["cpu"])
    assert meta == dict(cpu=cpu, rounds=16, ms=100, links=run.hashes([folder / "links.json"]))
    assert {p.name for p in group.iterdir()} == {
        "provenance.json", *(str(i + 1) for i in range(len(windows)))}
    accepted = []
    pair = PAIRS[name]
    for i, window in enumerate(windows, 1):
        dest = group / str(i)
        assert window["sha256"] == run.hashes(dest.iterdir()) and len(accepted) < 2
        eligible = quiet(dest, cpu)
        status = "quiet" if eligible else "busy sibling, excluded"
        print(f"\n### {folder.name} {name} series {i} ({status})")
        activity(dest, window, cpu, shared, intervals)
        samples = read(dest, pair)
        replay.table()
        for case in BATCHES:
            print(f"| {pair[0]} → {pair[1]} ", end="")
            study.recover.report(samples, case, *pair)
        if eligible:
            accepted.append(samples)
    if partial:
        print(f"\n{len(accepted)} of 2 required quiet series recorded.")
        return
    assert len(accepted) == 2
    for case in BATCHES:
        first, second = [verdict(s, case, pair) for s in accepted]
        label = "text" if case[2] else "null"
        result = first if first == second else "inconclusive"
        yield f"| {folder.name} | {name} | {label} | {first} | {second} | {result} |"


def audit(archive, links_only, partial):
    print("# Paired 16-row weighted subscriber calls")
    print("\nPositive means slower for the second subscriber. Clears applies to one series.")
    if partial:
        print("\n**Attempts only.** No two-series decisions are reported.")
    shared, intervals, decisions = {}, [], []
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        assert {p.name for p in folder.iterdir()} <= {"links.json", *PAIRS}
        links(folder, shared)
        if not links_only:
            for name in PAIRS:
                if partial and not any((folder / name).glob("*")):
                    continue
                decisions.extend(series(folder, name, shared, intervals, partial))
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    if decisions:
        print("\n## Both quiet series")
        print("\n| Source bytes | Pair | Label | First | Second | Result |")
        print("|---:|---|---|---|---|---|")
        print(*decisions, sep="\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--links-only", action="store_true")
    mode.add_argument("--attempts-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.links_only, args.attempts_only)

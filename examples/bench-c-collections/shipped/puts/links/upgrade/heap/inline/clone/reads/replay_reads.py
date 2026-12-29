"""Audit the linked read paths, both cleanup policies and every timing attempt."""
import argparse
import csv
from hashlib import sha256
from itertools import combinations
from pathlib import Path

from collect_reads import (BUILD_INPUTS, CLIENTS, FIXTURE, HERE, LENGTHS, PINS, SAMPLER,
                           campaign, configure, eligible, load, lockfile, measure, recover, run, series)
from audit_clone import outcome, replay
from controls import busy

LOOPS = ("single", "conditional", "run")


def verify_loop(lines, side, symbols, loop, label):
    """Follow one complete iteration including returns from Rust and the tail release."""
    getter, drop = campaign.exports(side)
    inner = set(symbols) - {getter, drop}
    assert len(inner) == (side != "develop")
    if side == "trial":
        name, = inner
        assert "LabelledPayload$u20$as$u20$core..clone..Clone" in name
        assert symbols[name]["size"] == 187
    elif side == "legacy":
        name, = inner
        assert name.startswith("_ZN13perftest_flat11storage_get17h")
    rows = []
    for line in lines:
        image, pc, raw, asm = line.split(maxsplit=3)
        rows.append((image, int(pc, 16), bytes.fromhex(raw), asm))
    assert rows[0][0] == "c" and rows[0][3].endswith(f"<{getter}>")
    stack, calls, counts = [], [], {}
    for (image, pc, raw, asm), following in zip(rows, rows[1:] + rows[:1]):
        if image == "l":
            symbol, = [name for name, spec in symbols.items()
                       if 0 <= pc - int(spec["address"], 16) < spec["size"]]
            counts[symbol] = counts.get(symbol, 0) + 1
        else:
            assert image == "c"
        end = pc + len(raw)
        expected = image, end
        op = asm.split()[0]
        if raw[:2] in (b"\xff\x15", b"\xff\x25"):
            slot = end + int.from_bytes(raw[2:], "little", signed=True)
            assert len(raw) == 6 and f"# {slot:x} " in asm
            if image == "c":
                target = asm.split()[-1].strip("<>")
                assert target in (getter, drop)
            else:
                address, target = asm.split(" -> ")[1].split()
                if target in inner:
                    assert int(address, 16) == int(symbols[target]["address"], 16)
            calls.append(target)
            if target in symbols:
                stack.append(expected)
                expected = "l", int(symbols[target]["address"], 16)
            elif raw[:2] == b"\xff\x25":
                assert "___rust_dealloc" in target
                expected = stack.pop()
        elif raw == b"\xc3":
            expected = stack.pop()
        elif op.startswith("j"):
            offset = int.from_bytes(raw[1:] if len(raw) == 2 else raw[-4:], "little", signed=True)
            assert end + offset == int(asm.split()[1], 16)
            if op == "jmp" or following[:2] != expected:
                expected = image, end + offset
        else:
            assert op not in ("call", "ret")
        assert following[:2] == expected, (asm, following)
    assert not stack
    drops = loop == "single" or label
    targets = [getter, *inner]
    if label:
        targets += ["___rust_no_alloc_shim", "___rust_alloc", "alloc..string..String"]
    if drops:
        targets.append(drop)
    if label:
        targets += ["___rust_dealloc"] * 2
    assert len(targets) == len(calls)
    assert all(want in got for want, got in zip(targets, calls, strict=True))
    assert bool(counts.get(drop)) == bool(drops)
    client = [raw.hex() for image, _, raw, _ in rows if image == "c"]
    # ID 55 adds to memory. ID 7 keeps a register sum, with the legacy
    # row starting 32 bytes higher in its stack frame.
    legacy_run = loop == "run" and side == "legacy"
    addition = "490106" if loop != "run" else ("4c037c2420" if legacy_run else "4c033424")
    label_test = "48837c244000" if legacy_run else "48837c242000"
    assert client[1] == ("84c0" if side == "legacy" else "85c0")
    assert client.count(addition) == 1
    assert client.count(label_test) == int(loop != "single")
    if loop != "single":
        assert client.index(label_test) == client.index(addition) + 1
    return (len(client), counts[getter], sum(counts[name] for name in inner),
            counts.get(drop, 0), len(rows))


def check_builds(folder, n, shared):
    info = load(folder / "links.json")
    prior = load(HERE.parent / "results" / str(n) / "links.json")
    assert info["inputs"] == run.hashes(BUILD_INPUTS)
    assert info["lock"] == prior["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
    assert info["flags"] == run.FLAGS and info["san"] == measure.SAN
    assert info["paths"] == run.hashes(folder.glob("*.txt"))
    for key in ("rustc", "cargo", "flags", "jobs"):
        assert info[key] == prior[key]
    for key in ("model", "cache", "cc", "ld", "kernel", "libc", "gdb", "python"):
        assert shared.setdefault(key, info[key]) == info[key]
    print("\n| Build | Loop | Label | C | Getter | Inner | Drop | Total |")
    print("|---|---|---|---:|---:|---:|---:|---:|")
    for side, pin in PINS.items():
        record = info[side]
        abi = "legacy" if side == "legacy" else "develop"
        for key in ("revision", "cargo", "profiles", "linker"):
            assert record[key] == prior[side][key]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        assert record["checks"] == ["optimized", "count", "ASan+UBSan+leaks"]
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(abi, PINS[abi])):
            assert record["sha256"][file] == sha256(data).hexdigest()
        for client in CLIENTS:
            configure(client)
            san = record["sanitized"][client]
            size = 38 if client == "55" else 37
            assert san["counts"] == [[2, size, size, 2] if case[2] else [0] * 4
                                     for case in recover.CASES]
            key = abi, client, "san_count"
            assert shared.setdefault(key, san["binary"]) == san["binary"]
            assert set(record[client]) == set(series.ARTIFACTS)
            for file in ("bindings.h", "bindings.rs", run.LIB):
                assert record[client][file] == record["sha256"][file]
            for file in campaign.KINDS:
                key = abi, client, file
                assert shared.setdefault(key, record[client][file]) == record[client][file]
        for loop in LOOPS:
            for label, kind in enumerate(("null", "text")):
                path = (folder / f"{side}-{loop}-{label}.txt").read_text().splitlines()
                counts = verify_loop(path, side, record["symbols"], loop, label)
                print(f"| {side} | {loop} | {kind} | " + " | ".join(map(str, counts)) + " |")
    return info


def read_control(folder):
    # The older driver's text has 13 bytes. Its loop accumulates ID 7.
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,side,repeat,alloc,realloc,bytes,free".split(",")
        for case, side, repeat in recover.counts():
            row = next(rows)
            assert row[:5] == [*recover.key(case), side, str(repeat)]
            assert list(map(int, row[5:])) == ([2, 0, 37, 2] if case[2] else [0] * 4)
        assert next(rows, None) is None
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(",")
        for case, r, slot, side in recover.schedule():
            row = next(rows)
            assert row[:6] == [*recover.key(case), str(r), str(slot), side]
            calls, wall, cpu, total = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and total == 7 * calls
            samples.setdefault((case, r, side), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def audit_group(folder, info, client, shared, intervals):
    configure(client)
    group = folder / client
    meta = load(group / "provenance.json")
    assert meta["client"] == client and meta["rounds"] == 16 and meta["ms"] == 100
    assert meta["sampler"] == run.hashes(SAMPLER) and meta["fixture"] == run.hashes(FIXTURE)
    assert meta["links"] == run.hashes([folder / "links.json"])
    assert shared.setdefault("cpu", meta["cpu"]) == meta["cpu"]
    assert series.artifacts(meta) == {s: info[s][client] for s in PINS}
    attempts = meta["windows"]
    assert {p.name for p in group.iterdir()} == {
        "provenance.json", *(str(i + 1) for i in range(len(attempts)))}
    accepted = []
    for index, window in enumerate(attempts, 1):
        dest = group / str(index)
        assert set(window["sha256"]) == {"counts.csv", "samples.csv"}
        assert window["sha256"] == run.hashes(dest.iterdir())
        assert window["artifacts"] == series.artifacts(meta)
        start, end = window["start"], window["end"]
        assert start["utc"] < end["utc"] and start["ticks"].keys() == end["ticks"].keys()
        assert len(start["ticks"]) == 2 and f'cpu{meta["cpu"]}' in start["ticks"]
        if index > 1:
            assert attempts[index - 2]["end"]["utc"] <= start["utc"]
        intervals.append((start["utc"], end["utc"]))
        assert len(accepted) < 2
        quiet = eligible(dict(window, cpu=meta["cpu"]))
        status = "quiet" if quiet else "excluded"
        print(f"\n### ID {client} series {index} ({status})")
        activity = ", ".join(f"{c} {busy(window, c):.2f}% busy" for c in start["ticks"])
        print(f'\n{start["utc"]} to {end["utc"]}, {activity}')
        samples = recover.read(dest) if client == "55" else read_control(dest)
        if quiet:
            accepted.append(samples)
        replay.table()
        for case in recover.CASES:
            for a, b in combinations(PINS, 2):
                print(f"| {a} → {b} ", end="")
                recover.report(samples, case, a, b)
    assert len(accepted) == 2
    for case in recover.CASES:
        for a, b in combinations(PINS, 2):
            first, second = [outcome(s, case, a, b) for s in accepted]
            result = first if first == second else "inconclusive"
            yield (folder.name, client, recover.key(case)[0][8:], "text" if case[2] else "null",
                   f"{a} → {b}", first, second, result)


def audit(archive, paths_only=False):
    shared, intervals, decisions = {}, [], []
    print("# Single-row C reads\n\nPositive means slower on B. Clears applies to one series.")
    for n in LENGTHS:
        print(f"\n## {n} source bytes")
        folder = archive / str(n)
        info = check_builds(folder, n, shared)
        if not paths_only:
            for client in CLIENTS:
                decisions.extend(audit_group(folder, info, client, shared, intervals))
    if paths_only:
        return
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    print("\n## Both quiet series\n")
    print("| Bytes | ID | Loop | Label | Pair | First | Second | Result |")
    print("|---:|---:|---|---|---|---|---|---|")
    for row in decisions:
        print("| " + " | ".join(row) + " |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, default=HERE / "results")
    parser.add_argument("--paths-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.paths_only)

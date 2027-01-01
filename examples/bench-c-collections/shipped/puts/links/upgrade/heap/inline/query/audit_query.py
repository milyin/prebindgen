"""Replay link checks, every raw attempt and two-series decisions."""
import argparse
import csv
from datetime import datetime
from hashlib import sha256
from pathlib import Path
import re
import subprocess

from clients import (BATCHES, CLIENTS, FILES, HERE, LENGTHS, PINS, WRITERS,
                     batches, counts, idle, load, lockfile, measure, quiet, run, schedule, study)
from audit_integrated import check_callers, replay, verdict


def normalize(lines):
    """Keep opcodes and local branches. Remove only RIP disp32 and direct call rel32."""
    code = bytearray()
    for raw, asm in lines:
        data = bytearray.fromhex(raw)
        if "(%rip)" in asm or data[0] == 0xe8:
            assert len(data) >= 5
            data[-4:] = bytes(4)
        code.extend(data)
    return bytes(code)


def slice_code(text):
    bodies = {}
    for line in text.splitlines():
        if line.startswith("  "):
            pc, offset, raw, asm = line.split(maxsplit=3)
            assert int(pc, 16) == int(start, 16) + int(offset, 16)
            body.append((raw, asm))
        else:
            name, _, addr, size, _ = line.split()
            start = addr.rstrip(",")
            body = []
            bodies[name] = (start, int(size), body)
    (writer, entry) = bodies
    address, length, rust = bodies[writer]
    exported, size, wrapper = bodies[entry]
    assert writer.startswith("_ZN13perftest_flat") and entry in writer
    assert f" -> {address} {writer}" in next(asm for _, asm in wrapper if asm.startswith("call"))
    assert length == len(normalize(rust)) == 604 and size == len(normalize(wrapper))
    return exported, address, normalize(wrapper), normalize(rust)


def instructions(lines):
    pc = int(lines[0].split()[0], 16)
    for line in lines[1:]:
        address, raw, asm = line.split("\t", 2)
        assert int(address[:-1], 16) == pc
        pc += len(bytes.fromhex(raw))
        yield raw, asm


def callback_code(linked, prior):
    for name in (*batches.CLIENTS, "dispatch", "entry"):
        lines = linked[name]
        symbol = lines[0].split("<")[-1].split("17h")[0]
        assert symbol == prior[name][0].split("<")[-1].split("17h")[0]
        if name == "entry":
            first = next(line for line in lines if "\tcall" in line)
            pc, raw, _ = first.split("\t", 2)
            code = bytes.fromhex(raw)
            assert code[:2] == b"\xff\x15" and len(code) == 6
            slot = int(pc[:-1], 16) + 6 + int.from_bytes(code[2:], "little", signed=True)
            assert hex(slot) == linked["got"] and f"# {slot:x} " in first
            assert normalize(instructions(lines)) == normalize(instructions(prior[name]))
        else:
            # No layout changes allowed within a subscriber or the Rust tail dispatch.
            assert list(instructions(lines)) == list(instructions(prior[name]))
    return [int(linked[k][0].split()[0], 16) for k in (*batches.CLIENTS, "entry", "dispatch")]


def check_counts(path):
    with path.open() as f:
        rows = csv.reader(f)
        assert next(rows) == ["client", *study.COUNTS]
        for client in CLIENTS:
            for (_, n, label), side, repeat in counts(client):
                blocks = requested = 0
                if client in WRITERS:
                    blocks = int(n > 0) + 32 * label
                    requested = n * (40 + (38 if client == "heap" else 37) * label)
                expected = (client, n, label, side, repeat, blocks, 0, requested, blocks)
                assert next(rows) == list(map(str, expected))
        assert next(rows, None) is None


def verify(folder, n, shared):
    prior = HERE.parent / "integrated/results" / str(n)
    previous = load(prior / "links.json")
    callbacks = load(batches.HERE / "results/provenance.json")
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(FILES)
    assert info["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes([*folder.glob("*.txt"), folder / "checks.csv"])
    check_counts(folder / "checks.csv")
    assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
    for key in ("rustc", "cargo", "flags", "san", "jobs"):
        assert info[key] == previous[key]
    for key in ("cache", "cc", "ld", "model", "kernel", "libc", "python"):
        assert shared.setdefault(key, info[key]) == info[key]
    print("\n| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |")
    print("|---|" + "---:|" * 8)
    for side, pin in PINS.items():
        record, before = info[side], previous[side]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        for key in ("cargo", "profiles"):
            assert record[key] == before[key]
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, pin)):
            assert record["sha256"][file] == sha256(data).hexdigest()
        if side == "develop":
            prefix = f"{pin}:examples/perftest-c/generated"
            files = run.output("git", "ls-tree", "--name-only", prefix).splitlines()
            assert len(files) == 6 and record["generated"] == {
                f: sha256(subprocess.check_output(["git", "show", f"{prefix}/{f}"], cwd=run.ROOT)).hexdigest()
                for f in files}
        for client in (*CLIENTS, "ownership"):
            hashes = record[client]
            assert all(re.fullmatch("[0-9a-f]{64}", digest) for digest in hashes.values())
            for file in ("bindings.h", run.LIB):
                assert hashes[file] == record["sha256"][file]
            if client == "ownership":
                assert hashes["ownership.c"] == before[client]["ownership.c"]
                continue
            assert hashes["bindings.rs"] == record["sha256"]["bindings.rs"]
            for exe in ("time", "count", "san"):
                assert shared.setdefault((side, client, exe), hashes[exe]) == hashes[exe]
        for exe in ("time", "count"):
            assert record["weighted"][exe] == record["sha256"][exe]
        path = record["slice"]["paths"]["time"]
        check_callers(dict(record, control_loop=path["caller"]), before, side, shared)
        listing = f"{side}.txt"
        entry, writer, wrapper, rust = slice_code((folder / listing).read_text())
        assert (wrapper, rust) == slice_code((prior / listing).read_text())[2:]
        assert (path["entry"], record["slice"]["writer"]) == (entry, writer)
        assert wrapper.startswith(bytes.fromhex(path["success"]))
        assert shared.setdefault("writer", rust) == rust
        assert record["slice"]["normalized"] == sha256(rust).hexdigest()
        locations = callback_code(record["linked"], callbacks[side]["linked"])
        heap = record["heap_loop"]["timed"]["call"]
        control = path["caller"]["call"]
        print(f"| {side} | {heap} | {control} | {entry} | {writer} ({int(writer, 16) % 64}) |",
              " ".join(f"{a:#x} ({a % 64}) |" for a in locations))
    for side in PINS:
        print(f"\nLoaded {side} SHA-256 `{info[side]['sha256'][run.LIB]}`")


def read(dest, client):
    if client in WRITERS:
        return replay.read(dest, [], 14 if client == "heap" else 13)
    with (dest / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == study.COUNTS
        for case, side, repeat in counts(client):
            assert next(rows) == list(map(str, (*case[1:], side, repeat, 0, 0, 0, 0)))
        assert next(rows, None) is None
    samples = {}
    with (dest / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == study.HEADER
        for case, fields in schedule(client):
            row = next(rows)
            assert row[:6] == list(map(str, fields))
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and calls.bit_count() == 1
            expected = 120 if client == "ids" else measure.compare.checksum(*case)
            assert checksum == calls * expected
            samples.setdefault((case, fields[0], fields[3]), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def series(folder, client, shared, intervals, attempts_only=False):
    group = folder / client
    meta = load(group / "provenance.json")
    windows = meta.pop("windows")
    cpu = shared.setdefault("cpu", meta["cpu"])
    assert meta == dict(cpu=cpu, rounds=16, ms=100, links=run.hashes([folder / "links.json"]))
    assert {p.name for p in group.iterdir()} == {
        "provenance.json", *(str(i + 1) for i in range(len(windows)))}
    accepted = []
    cases = study.CASES if client in WRITERS else BATCHES
    for i, window in enumerate(windows, 1):
        dest = group / str(i)
        assert window["sha256"] == run.hashes(dest.iterdir()) and len(accepted) < 2
        before, after = window["before"], window["after"]
        with (dest / "host.csv").open() as f:
            host = list(csv.DictReader(f))
        keys = {key for key in host[0] if re.fullmatch("cpu[0-9]+", key)}
        assert len(keys) == 2 and f"cpu{cpu}" in keys
        assert keys == before["ticks"].keys() == after["ticks"].keys()
        assert shared.setdefault("cpus", keys) == keys
        elapsed = datetime.fromisoformat(after["utc"]) - datetime.fromisoformat(before["utc"])
        assert elapsed.total_seconds() >= 5
        for key in keys:
            ticks = [before["ticks"][key], after["ticks"][key],
                     *[(int(row[key]), int(row[key + "_idle"])) for row in host]]
            for (a, x), (b, y) in zip(ticks, ticks[1:]):
                assert 0 <= y - x <= b - a
        assert idle(before["ticks"], after["ticks"])
        eligible = quiet(dest, cpu)
        status = "quiet" if eligible else "busy sibling, excluded"
        print(f"\n### {folder.name} {client} series {i} ({status})")
        start, end = replay.activity(dest, cpu, [])
        assert before["utc"] < after["utc"] <= start < end
        intervals.append((before["utc"], end))
        samples = read(dest, client)
        replay.table()
        for case in cases:
            print("| legacy → develop ", end="")
            study.recover.report(samples, case, *PINS)
        if eligible:
            accepted.append(samples)
    if attempts_only:
        print(f"\n{len(accepted)} of 2 required quiet series recorded.")
        return
    assert len(accepted) == 2, f"{folder.name} {client} needs two quiet series"
    for case in cases:
        first, second = [verdict(s, case) for s in accepted]
        result = first if first == second else "inconclusive"
        label = "text" if case[2] else "null"
        yield f"| {folder.name} | {client} | {label} | {first} | {second} | {result} |"


def audit(archive, links_only, attempts_only=False):
    print("# Paired 16-row calls on the query merge")
    print("\nPositive means slower on develop. Parentheses give offsets modulo 64.")
    if attempts_only:
        print("\n**Attempts only.** No two-series decisions are reported.")
    shared, intervals, decisions = {}, [], []
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        verify(folder, n, shared)
        if not links_only:
            for client in CLIENTS:
                if attempts_only and not any((folder / client).glob("*")):
                    continue
                decisions.extend(series(folder, client, shared, intervals, attempts_only))
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    if decisions:
        print("\n## Both quiet series")
        print("\n| Source bytes | Caller | Label | First | Second | Result |")
        print("|---:|---|---|---|---|---|")
        print(*decisions, sep="\n")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--links-only", action="store_true")
    mode.add_argument("--attempts-only", action="store_true",
                      help="verify recorded attempts in a partial archive without reporting decisions")
    args = parser.parse_args()
    audit(args.archive, args.links_only, args.attempts_only)

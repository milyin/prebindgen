"""Verify the builds and every paired window, including excluded attempts."""
import argparse
from hashlib import sha256
from itertools import combinations
import json
from pathlib import Path

from campaign import (HERE, KINDS, LENGTHS, LOOPS, PINS, SOURCE, configure, eligible, exports,
                      hinted_source, load, measure, recover, run, series)
from controls import busy
import replay


def check_code(record, side, prior, n):
    abi = "legacy" if side == "legacy" else "develop"
    getter, drop = exports(abi)
    linked = record["linked"]
    assert record["linked_sha256"] == sha256(json.dumps(linked, sort_keys=True).encode()).hexdigest()
    original = load(SOURCE.parent / "results/provenance.json")[abi]["linked"]
    for name in LOOPS:
        # Match the entire earlier ID 55 loop, including the success branch,
        # ID addition and the control's extra branch around the drop.
        actual = []
        for line in linked[name]:
            address, _, asm = line.split(maxsplit=2)
            actual.append(f"{address}:\t{asm}")
        assert actual == [line.strip() for line in original[name][1:]]
    if abi == "legacy":
        flat, = set(linked) - {*LOOPS, getter, drop}
        assert "storage_get17h" in flat
    else:
        expected = prior["nearby"][getter]
        assert int(linked[getter][0].split()[0], 16) == int(expected["address"], 16)
        assert sum(len(bytes.fromhex(line.split()[1])) for line in linked[getter]) == expected["size"]
        # The writer study captured only the successful, null-label path.
        old = (HERE.parent / "checks/get.txt").read_text()
        trace = old.split(f"{n} {side} {getter} at ")[1].splitlines()[1:]
        actual = {line.split()[0]: line.split()[1] for line in linked[getter]}
        for line in trace:
            if not line.startswith("  "):
                break
            pc, _, raw, _ = line.split(maxsplit=3)
            assert actual[pc] == raw
    # The null branch follows either a load and test or five intervening
    # stores clearing the row. The text path frees the buffer and owner.
    body = [line.split(maxsplit=2)[2] for line in linked[drop]]
    label = next(i for i, line in enumerate(body) if "0x20(%rdi),%rbx" in line)
    test = next(i for i, line in enumerate(body) if line.startswith("test") and "%rbx,%rbx" in line)
    stores = body[label + 1:test]
    assert len(stores) == (0 if abi == "legacy" else 5)
    assert all("$0x0," in line and "(%rdi)" in line for line in stores)
    assert body[test + 1].startswith("je ")
    assert any("$0x18,%esi" in line for line in body[test + 2:])
    columns = []
    for name in (*LOOPS, getter, drop):
        code = linked[name]
        address = int(code[0].split()[0], 16)
        size = sum(len(bytes.fromhex(line.split()[1])) for line in code)
        columns.append(f"{address:#x} ({size})")
    same = record["sha256"][run.LIB] == prior["sha256"][run.LIB]
    print(f"| {side} | " + " | ".join(columns) + f" | {'yes' if same else 'no'} |")


def check_writer(record, side, prior):
    lines = (prior / f"{side}.txt").read_text().splitlines()
    panic_offset = {"legacy": "+08f", "develop": "+0d2", "hint": "+337"}[side]
    for number, replacement in record["writer_changes"].items():
        index = int(number) - 1
        assert 0 <= index < len(lines)
        old = lines[index]
        pc, offset, raw, asm = replacement.split(maxsplit=3)
        assert [pc, offset] == old.split()[:2]
        assert "(%rip)" in old and "(%rip)" in replacement
        if raw == old.split()[2]:
            # LLVM symbol annotations can vary without changing the instruction.
            assert old.partition(" <")[0] == replacement.partition(" <")[0]
        else:
            # Only the disp32 of lea message(%rip),%rdi before panic_fmt may move.
            assert offset == panic_offset and "panic_fmt" in lines[index + 3]
            assert raw.startswith("488d3d") and len(raw) == 14
            disp = int.from_bytes(bytes.fromhex(raw[6:]), "little", signed=True)
            target = int(pc, 16) + 7 + disp
            assert asm.split()[:4] == ["lea", f"{disp:#x}(%rip),%rdi", "#", f"{target:x}"]
        lines[index] = replacement
    assert record["writer_sha256"] == sha256(("\n".join(lines) + "\n").encode()).hexdigest()


def builds(info, n, shared):
    prior = HERE.parent / "results" / str(n)
    previous = load(prior / "links.json")
    assert info["fixture"] == run.hashes(series.INPUTS)
    assert info["rounds"] == 16 and info["ms"] == 100
    assert info["flags"] == run.FLAGS and info["sanitizers"] == measure.SAN
    assert info["hinted_sha256"] == sha256(hinted_source()).hexdigest() == previous["hinted_sha256"]
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["cache"]["bytes"] == previous["cache"]["bytes"]
    for key in ("model", "cache", "jobs", "cc", "rustc", "cargo", "ld", "glibc", "kernel"):
        assert shared.setdefault(key, info[key]) == info[key]
    for key in ("rustc", "cargo", "jobs"):
        assert info[key] == previous[key]
    print("\n| Build | Single (bytes) | Conditional (bytes) | Get (bytes) | Drop (bytes) | Same library hash as writes |")
    print("|---|---|---|---|---|---|")
    for side, pin in PINS.items():
        record = info[side]
        abi = "legacy" if side == "legacy" else "develop"
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["checks"] == ["optimized", "count", "ASan+UBSan+leaks"]
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        for key in ("cargo", "profiles"):
            assert record[key] == previous[side][key]
        check_writer(record, side, prior)
        assert set(record["sha256"]) == set(series.ARTIFACTS)
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(abi, PINS[abi])):
            assert record["sha256"][file] == sha256(data).hexdigest()
        for kind in KINDS:
            assert shared.setdefault((abi, kind), record["sha256"][kind]) == record["sha256"][kind]
        check_code(record, side, previous[side], n)


def audit(archive):
    print("# Paired reads of ID 55\n\nPositive means slower on B. Clears applies to one series.")
    shared, intervals = {}, []
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        info = load(folder / "provenance.json")
        print(f"\n## {n} source bytes")
        assert info["sampler"] == run.hashes(recover.INPUTS)
        assert shared.setdefault("cpu", info["cpu"]) == info["cpu"]
        builds(info, n, shared)
        attempts = info["windows"]
        assert {p.name for p in folder.iterdir()} == {
            "provenance.json", *(str(i + 1) for i in range(len(attempts)))}
        accepted = 0
        for index, window in enumerate(attempts, 1):
            dest = folder / str(index)
            assert set(window["sha256"]) == {"counts.csv", "samples.csv"}
            assert window["sha256"] == run.hashes(dest.iterdir())
            assert window["artifacts"] == series.artifacts(info)
            start, end = window["start"], window["end"]
            assert start["utc"] < end["utc"] and start["ticks"].keys() == end["ticks"].keys()
            assert len(start["ticks"]) == 2 and f'cpu{info["cpu"]}' in start["ticks"]
            if index > 1:
                assert attempts[index - 2]["end"]["utc"] <= start["utc"]
            intervals.append((start["utc"], end["utc"]))
            assert accepted < 2
            quiet = eligible(dict(window, cpu=info["cpu"]))
            accepted += quiet
            print(f"\n### {n} series {index} ({'quiet' if quiet else 'excluded'})")
            activity = ", ".join(f"{c} {busy(window, c):.2f}% busy" for c in start["ticks"])
            print(f'\n{start["utc"]} to {end["utc"]}, {activity}')
            samples = recover.read(dest)
            replay.table()
            for case in recover.CASES:
                for a, b in combinations(PINS, 2):
                    print(f"| {a} → {b} ", end="")
                    recover.report(samples, case, a, b)
        assert accepted == 2
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group()
    source.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    source.add_argument("--prepared", type=Path, metavar="RUN", help="check prepared builds before sampling")
    args = parser.parse_args()
    configure()
    if args.prepared:
        shared = {}
        for n in LENGTHS:
            base = args.prepared / str(n) / "singles"
            info = load(base / "build.json")
            series.frozen(base, info)
            print(f"## {n} source bytes")
            builds(info, n, shared)
    else:
        audit(args.archive)

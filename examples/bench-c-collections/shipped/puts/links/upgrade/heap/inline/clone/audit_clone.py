"""Recount the linked second writes before evaluating any paired timings."""
import argparse
from hashlib import sha256
from itertools import combinations
from pathlib import Path
import re
import sys

from record_clone import FIRST, HERE, LENGTHS, PINS, load, lockfile, measure, run, study
from time_clone import CLIENTS, RECORD_INPUTS, TIMED
from audit_integrated import check_callers, compare_code, direction
from audit_inline import audit_series, quiet, replay

sys.path.insert(0, str(FIRST))
from trace import costs, decode, repeated, walk


def verify(folder, n, shared, timed):
    prior = HERE.parent / "integrated/results" / str(n)
    previous = load(prior / "links.json")
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(study.INPUTS if timed else RECORD_INPUTS)
    assert info["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes(folder.glob("*.txt"))
    assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
    for key in ("rustc", "cargo", "flags", "jobs"):
        assert info[key] == previous[key]
    for key in ("cache", "cc", "gdb"):
        assert shared.setdefault(key, info[key]) == info[key]
    if timed:
        assert info["san"] == measure.SAN
        for key in ("ld", "model", "kernel", "libc", "python"):
            assert shared.setdefault(key, info[key]) == info[key]
    pins = TIMED if timed else PINS
    for name, pin in pins.items():
        side = "legacy" if name == "legacy" else "develop"
        record = info[name]
        before = previous[side]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["develop"]["source_root"]
        assert record["source_root"]["bytes"] == n
        for key in ("cargo", "profiles"):
            assert record[key] == before[key]
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, pins[side])):
            assert record["sha256"][file] == sha256(data).hexdigest()
        if name != "trial":
            compare_code(folder / f"{name}.txt", prior, name)
        if name in PINS:
            for file in ("bindings.h", run.LIB):
                assert record["counter"][file] == record["sha256"][file]
            assert record["counter"]["count"] == info["develop"]["counter"]["count"]
            assert record["counts"] == [[0, 0, 0, 0], [1, 0, 640, 1], [33, 0, 1248, 33]]
        if timed:
            check_callers(record, before, side, shared)
            for client in (*CLIENTS, "ownership"):
                for file in ("bindings.h", run.LIB):
                    assert record[client][file] == record["sha256"][file]
                if client == "ownership":
                    assert len(record[client]["lsan"]) == 64
                    assert record[client]["ownership.c"] == before[client]["ownership.c"]
                    continue
                assert record[client]["bindings.rs"] == record["sha256"]["bindings.rs"]
                executables = ["time", "san", "count"]
                if client == "heap":
                    executables.append("lsan")
                for exe in executables:
                    assert shared.setdefault((side, client, exe), record[client][exe]) == record[client][exe]
            if name in PINS:
                assert record["counter"]["count"] == record["heap"]["count"]
    return info


def outcome(samples, case, a, b):
    changes, repeats = [], []
    for r in range(16):
        left, right = [[w for w, _ in samples[case, r, name]] for name in (a, b)]
        changes.append(100 * (sum(right) / sum(left) - 1))
        repeats.extend(100 * abs(y / x - 1) for x, y in (left, right))
    return direction(changes, repeats)


def decisions(archive, cpu):
    print("\n## Both quiet series\n")
    print("| Bytes | Caller | Label | Pair | First | Second | Result |")
    print("|---:|---|---|---|---|---|---|")
    for n in LENGTHS:
        for client in CLIENTS:
            group = archive / str(n) / client
            attempts = load(group / "provenance.json")["windows"]
            runs = [group / str(i + 1) for i in range(len(attempts))]
            samples = [replay.read(d, [], 14 if client == "heap" else 13)
                       for d in runs if quiet(d, cpu)]
            for case in study.CASES:
                label = "text" if case[2] else "null"
                for a, b in combinations(TIMED, 2):
                    first, second = [outcome(s, case, a, b) for s in samples]
                    result = first if first == second else "inconclusive"
                    print(f"| {n} | {client} | {label} | {a} → {b} | {first} | {second} | {result} |")


def entry_path(text, code):
    start, body = code["entry"]
    path = []
    for pc, (_, asm) in body.items():
        path.append(("entry", pc, asm))
        assert not asm.startswith("j")
        if asm == "ret":
            break
    call, = [pc for _, pc, asm in path if asm.startswith("call")]
    assert re.search(rf"^  {start+call:x} .* -> {code['writer'][0]:#x} _ZN13perftest_flat", text, re.M)
    assert costs(path) == (14, 6, 0, 0, 1, 1)
    return path


def check_calls(text, path, label):
    # The debugger steps over indirect calls. Account for each target,
    # including the deallocator loaded once before dropping the old rows.
    writer = text.split("\nlabelled_storage_put_slice at ")[0]
    lines = {int(row.split()[1], 16): row for row in writer.splitlines() if row.startswith("  ")}
    shim, alloc, free = "___rust_no_alloc_shim", "___rust_alloc", "___rust_dealloc"
    string = "alloc..string..String$u20$as$u20$core..clone..Clone"
    targets = []
    for _, pc, asm in path:
        if not asm.startswith("call"):
            continue
        row = lines[pc]
        if asm.split()[1].startswith("*%"):
            register = asm.split()[1][1:]
            row, = [line for line in lines.values() if f"(%rip),{register} -> " in line
                    and line.endswith("___rust_dealloc")]
        assert " -> " in row
        target = row.split()[-1]
        matches = [k for k in (shim, alloc, free, string) if k in target]
        assert len(matches) == 1, target
        targets.extend(matches)
    assert targets == [shim, alloc] + [shim, alloc, string] * (16 * label) + [free] * (32 * label + 1)


LOOPS = {"develop": ((0xaf, 0xa9), (0x1a9, 0x1a7)),
         "trial": ((0xb8, 0xb6), (0x179, 0x177))}


def split(path, name):
    clone, drop = [repeated(path, "writer", *bounds) for bounds in LOOPS[name]]
    start, old = path.index(clone[0]), path.index(drop[0])
    assert start + 16 * len(clone) <= old
    fixed = path[:start] + path[start + 16 * len(clone):old] + path[old + 16 * len(drop):]
    assert fixed[-1][2] == "ret"
    return fixed, clone, drop


def section(item):
    address, instructions = item
    size = sum(length for length, _ in instructions.values())
    return f"{address:#x} ({size})", size


def paths(folder, info):
    print("\n| Build | Entry (B) | Writer (B) | Row clone symbol (B) | Sum (B) | Library .text (B) |")
    print("|---|---|---|---|---:|---:|")
    rows = []
    null = {}
    for name in PINS:
        text = (folder / f"{name}.txt").read_text()
        code = decode(text)
        assert set(code) == {"entry", "writer"}
        assert "catch_unwind" in text and "panic_cannot_unwind" in text
        entry = entry_path(text, code)
        c, c_size = section(code["entry"])
        w, w_size = section(code["writer"])
        symbol = folder / f"{name}-clone.txt"
        clone, extra = "absent", 0
        assert symbol.exists() == (name == "trial")
        if symbol.exists():
            listing = symbol.read_text()
            assert "LabelledPayload$u20$as$u20$core..clone..Clone$GT$5clone17h" in listing
            clone, extra = section(decode(listing)["writer"])
            assert extra == 187
        print(f"| {name} | {c} | {w} | {clone} | {c_size+w_size+extra} | {info[name]['text_bytes']} |")
        for label, kind in enumerate(("null", "text")):
            steps = (folder / f"{name}-{label}.txt").read_text()
            path = list(walk(code, steps))
            check_calls(text, path, label)
            fixed, row, drop = split(path, name)
            if not label:
                null[name] = len(entry) + len(path)
            for unit, segment in (("fixed", fixed), ("clone × 1", row), ("drop × 1", drop),
                                  ("writer", path), ("with C entry", entry + path)):
                rows.append((name, kind, unit, *costs(segment)))
    print("\n| Build | Labels | Work | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |")
    print("|---|---|---|---:|---:|---:|---:|---:|---:|")
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")
    assert null["trial"] < null["develop"], "stop before timing"


def audit(archive, paths_only, links_only):
    print("# Label-first Clone on the second 16-row write")
    windows, shared = [], {}
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        timed = (folder / "legacy.txt").exists()
        assert timed or paths_only
        info = verify(folder, n, shared, timed)
        paths(folder, info)
        if paths_only:
            continue
        print("\n| Build | Heap call | Control call | Entry | Writer | Loaded SHA-256 |")
        print("|---|---|---|---|---|---|")
        for name in TIMED:
            code = decode((folder / f"{name}.txt").read_text())
            print(f"| {name}", info[name]["heap_loop"]["timed"]["call"],
                  info[name]["control_loop"]["call"], hex(code["entry"][0]),
                  hex(code["writer"][0]), info[name]["sha256"][run.LIB], sep=" | ", end=" |\n")
        if not links_only:
            print("\nPositive means slower on the right. Clears applies to one series.")
            audit_series(folder, n, info, shared, windows)
    if not (paths_only or links_only):
        windows.sort()
        assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))
        decisions(archive, shared["cpu"])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    parser.add_argument("--paths-only", action="store_true")
    parser.add_argument("--links-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.paths_only, args.links_only)

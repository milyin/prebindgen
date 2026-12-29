"""Audit the measured code and replay each paired comparison, including exclusions."""
import argparse
from hashlib import sha256
from itertools import combinations
from pathlib import Path

from sample_cold import CLIENTS, HERE, LENGTHS, PINS, PROBES, load, lockfile, measure, run, study
from check_boundary import ERROR, SOURCE
from paths import verify
from audit_integrated import check_callers, direction
from audit_inline import audit_series, quiet, replay


def links(folder, n, shared):
    prior = load(HERE.parent / "integrated/results" / str(n) / "links.json")
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(study.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes(folder.glob("*.txt"))
    assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
    for key in ("rustc", "cargo", "flags", "san", "jobs"):
        assert info[key] == prior[key]
    for key in ("cache", "cc", "ld", "model", "kernel", "libc", "python", "boundary"):
        assert shared.setdefault(key, info[key]) == info[key]
    assert info["boundary"]["inputs"] == run.hashes(PROBES)
    print("\n| Build | Heap call | Control call | Entry (bytes) | Success instructions | "
          "Stack bytes | Writer call | Writer (mod 64) |")
    print("|---|---|---|---|---:|---:|---|---|")
    for name, pin in PINS.items():
        side = "legacy" if name == "legacy" else "develop"
        record = info[name]
        before = prior[side]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        for key in ("cargo", "profiles"):
            assert record[key] == before[key]
        check_callers(record, before, side, shared)
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, PINS[side])):
            assert record["sha256"][file] == sha256(data).hexdigest()
        for client in (*CLIENTS, "ownership"):
            for file in ("bindings.h", run.LIB):
                assert record[client][file] == record["sha256"][file]
            if client == "ownership":
                assert record[client]["ownership.c"] == before[client]["ownership.c"]
                continue
            assert record[client]["bindings.rs"] == record["sha256"]["bindings.rs"]
            for exe in ("time", "count", "san"):
                assert shared.setdefault((side, client, exe), record[client][exe]) == record[client][exe]
        if side == "develop":
            checks = info["boundary"][name]
            assert checks["revision"] == pin and checks["unwind_and_resume"] == "passed"
            assert checks[str(n)] == {"signal": "SIGABRT", "messages": [SOURCE, ERROR],
                                      run.LIB: record["sha256"][run.LIB]}
        entry, size, writer, count, stack, call = verify(folder, n, name)
        heap = record["heap_loop"]["timed"]["call"]
        control = record["control_loop"]["call"]
        print(f"| {name} | {heap} | {control} | {entry:#x} ({size}) | {count} | {stack} | "
              f"+{call:#x} | {writer:#x} ({writer % 64}) |")
    for name in PINS:
        print(f'\nLoaded {name} SHA-256 `{info[name]["sha256"][run.LIB]}`')
    return info


def verdict(samples, case, pair):
    changes, repeats = [], []
    for r in range(16):
        a, b = [[wall for wall, _ in samples[case, r, side]] for side in pair]
        changes.append(100 * (sum(b) / sum(a) - 1))
        repeats.extend(100 * abs(y / x - 1) for x, y in (a, b))
    return direction(changes, repeats)


def decisions(archive, cpu):
    print("\n## Both quiet series")
    print("\n| Source bytes | Caller | Label | Pair | First | Second | Result |")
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
                for pair in combinations(PINS, 2):
                    first, second = [verdict(s, case, pair) for s in samples]
                    result = first if first == second else "inconclusive"
                    print(f"| {n} | {client} | {label} | {' → '.join(pair)} | {first} | {second} | {result} |")


def audit(archive, links_only):
    print("# Paired 16-row writes with panic cleanup in a cold helper")
    print("\nPositive means slower on the right. Clears applies to one series.")
    windows, shared = [], {}
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        info = links(folder, n, shared)
        if not links_only:
            audit_series(folder, n, info, shared, windows)
    if not links_only:
        decisions(archive, shared["cpu"])
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    parser.add_argument("--links-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.links_only)

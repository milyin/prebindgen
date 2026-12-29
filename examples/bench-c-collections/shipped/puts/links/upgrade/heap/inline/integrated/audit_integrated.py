"""Replay the two shipped links against the preceding listings and every timing attempt."""
import argparse
from hashlib import sha256
from pathlib import Path
import re
from statistics import median, quantiles
import sys

from integrated import CLIENTS, HERE, LENGTHS, PINS, load, lockfile, measure, run, study
from audit_inline import audit_series, quiet, replay

sys.path.insert(0, str(HERE.parent / "singles"))
from replay_singles import check_writer


def compare_code(trace, prior, side):
    old = (prior / trace.name).read_text().splitlines()
    current = trace.read_text()
    pairs = list(zip(old, current.splitlines(), strict=True))
    changes = {i: b for i, (a, b) in enumerate(pairs, 1) if a != b}
    # Reuse the ID 55 replay's disp32 and panic_fmt checks. Also require the
    # entire Rust body, including every displacement, to match byte for byte.
    check_writer(dict(writer_changes=changes, writer_sha256=sha256(current.encode()).hexdigest()),
                 side, prior)
    writer, entry = re.findall(r"^(\S+) at (0x\w+), (\d+) bytes$", current, re.M)
    assert writer[2] == "604" and f" -> {writer[1]} {writer[0]}" in current
    changed = []
    for a, b in pairs:
        if a.split()[2] != b.split()[2]:
            pc, offset = b.split()[:2]
            assert int(pc, 16) == int(entry[1], 16) + int(offset, 16)
            changed.append(offset)
    return entry[1], writer[1], ", ".join(changed) or "none"


def check_callers(record, before, side, shared):
    assert record["control_loop"] == before["control_loop"]
    # GCC embeds the checkout name in assertions outside the measured loops.
    # Compare both loop records across checkouts and freeze .text within a run.
    heap = record["heap_loop"]
    for phase in ("calibration", "timed"):
        assert heap[phase] == before["heap_loop"][phase], (side, phase)
    text = heap["caller_text"]
    assert shared.setdefault((side, "caller_text"), text) == text


def verify(folder, n, shared):
    prior = HERE.parent / "extend/results" / str(n)
    previous = load(prior / "links.json")
    info = load(folder / "links.json")
    assert info["inputs"] == run.hashes(study.INPUTS)
    assert info["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["traces"] == run.hashes(folder.glob("*.txt"))
    assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
    for key in ("rustc", "cargo", "flags", "san", "jobs"):
        assert info[key] == previous[key]
    for key in ("cache", "cc", "ld", "model", "kernel", "libc", "python"):
        assert shared.setdefault(key, info[key]) == info[key]
    print("\n| Build | Heap call | Control call | C entry | Rust writer | Writer mod 64 | Changed instruction offsets |")
    print("|---|---|---|---|---|---:|---|")
    for side, pin in PINS.items():
        record = info[side]
        before = previous[side]
        assert record["revision"] == pin and record["linker"] == "LLD 21.1.8"
        assert record["source_root"] == info["legacy"]["source_root"]
        assert record["source_root"]["bytes"] == n
        for key in ("cargo", "profiles"):
            assert record[key] == before[key]
        check_callers(record, before, side, shared)
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, pin)):
            assert record["sha256"][file] == sha256(data).hexdigest()
        for client in (*CLIENTS, "ownership"):
            for name in ("bindings.h", run.LIB):
                assert record[client][name] == record["sha256"][name]
            if client == "ownership":
                assert record[client]["ownership.c"] == before[client]["ownership.c"]
                continue
            assert record[client]["bindings.rs"] == record["sha256"]["bindings.rs"]
            for exe in ("time", "count", "san"):
                assert shared.setdefault((side, client, exe), record[client][exe]) == record[client][exe]
        entry, writer, delta = compare_code(folder / f"{side}.txt", prior, side)
        heap = record["heap_loop"]["timed"]["call"]
        control = record["control_loop"]["call"]
        print(f"| {side} | {heap} | {control} | {entry} | {writer} | {int(writer, 16) % 64} | {delta} |")
    for side in PINS:
        digest = info[side]["sha256"][run.LIB]
        print(f"\nLoaded {side} SHA-256 `{digest}`")
    return info


def direction(changes, repeats):
    assert len(changes) == 16 and len(repeats) == 32
    change = median(changes)
    noise = quantiles(repeats, n=10, method="inclusive")[8]
    if abs(change) <= noise or sum(value * change > 0 for value in changes) < 14:
        return "inconclusive"
    return "loss" if change > 0 else "gain"


def verdict(samples, case):
    changes, repeats = [], []
    for r in range(16):
        a, b = [[wall for wall, _ in samples[case, r, side]] for side in PINS]
        changes.append(100 * (sum(b) / sum(a) - 1))
        repeats.extend(100 * abs(y / x - 1) for x, y in (a, b))
    return direction(changes, repeats)


def decisions(archive, cpu):
    # Use the raw ratios, including when a rounded change appears equal to p90.
    print("\n## Both quiet series")
    print("\n| Source bytes | Caller | Label | First | Second | Result |")
    print("|---:|---|---|---|---|---|")
    for n in LENGTHS:
        for client in CLIENTS:
            group = archive / str(n) / client
            attempts = load(group / "provenance.json")["windows"]
            runs = [group / str(i + 1) for i in range(len(attempts))]
            samples = [replay.read(d, [], 14 if client == "heap" else 13)
                       for d in runs if quiet(d, cpu)]
            for case in study.CASES:
                first, second = [verdict(s, case) for s in samples]
                result = first if first == second else "inconclusive"
                label = "text" if case[2] else "null"
                print(f"| {n} | {client} | {label} | {first} | {second} | {result} |")


def audit(archive, links_only):
    print("# Paired 16-row writes on integrated develop")
    print("\nPositive means slower on develop. Clears applies to one series.")
    windows, shared = [], {}
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        folder = archive / str(n)
        print(f"\n## {n} source bytes")
        info = verify(folder, n, shared)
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

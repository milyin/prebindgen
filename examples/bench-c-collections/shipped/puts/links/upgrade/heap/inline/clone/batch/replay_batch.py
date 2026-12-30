"""Replay the three groups and verify every launch against the matched builds."""
import argparse
import csv
from datetime import datetime
from hashlib import sha256
from pathlib import Path

from collect_batch import (FILES, GROUPS, HERE, INPUTS, LENGTHS, MATCHED, PINS, SHARED,
                           SOURCES, busy, cases, eligible, load, measure, reads, recover,
                           prepare, run, sample, slot_source)
from audit_clone import outcome, replay

BASES = ("legacy", "develop")


def expected(side, case):
    op, n, label = case
    blocks = 1 + (side == "legacy") if op == 4 else int(op in (7, 8))
    allocated = blocks + 2 * n * label
    return [allocated, 0, n * (40 * blocks + 38 * label), allocated]


def calls(side, case):
    op, n, label = case
    name = run.OPS[op].removeprefix("storage_")
    legacy = side == "legacy"
    path = ["c." + name, "Vec.clone" if op == 4 and not legacy else "rust." + name]
    if op == 8 and not legacy:
        path.append("rust.put_by_read")
    if op == 4 and legacy:
        path.append("Vec.clone")
    if label:
        path += ["String.clone"] * n
    if op == 4:
        path += (["payload_drop"] * n + ["perftest_free"] if legacy
                 else ["labelled_batch_view", "labelled_drop_batch"])
    if op == 10 and label:
        path.append("string_drop" if legacy else "labelled_drop_payload")
    return path


def verify_client(build, side, group, shared):
    record = build[group]
    assert record["checks"] == ["optimized", "count", "ASan+UBSan+leaks"]
    src = SOURCES[group]
    modern_slot = group == "slots" and side != "legacy"
    data = slot_source().encode() if modern_slot else src.read_bytes()
    assert record["source"] == {src.name: sha256(data).hexdigest()}
    artifacts = record["sha256"]
    assert set(artifacts) == set(FILES)
    for name in FILES:
        if name in SHARED:
            assert artifacts[name] == build["sha256"][name]
        else:
            key = group, side == "legacy", name
            assert shared.setdefault(key, artifacts[name]) == artifacts[name]
    rows = cases(group)
    assert record["optimized"] == record["sanitized"] == [expected(side, c) for c in rows]
    symbols = build["symbols"]
    assert record["hits"] == [[symbols[k][0] for k in calls(side, c)] for c in rows]


def verify_symbols(folder, side, symbols):
    if side == "legacy":
        return
    assert "row.clone" not in symbols
    listing = (folder / f"{side}.txt").read_text().splitlines()
    linked = {}
    for line in listing[1:]:
        pc, size, _, name, *rest = line.split()
        assert symbols[name] == [pc, int(size)]
        linked[name] = rest[2::3]
    for op in (4, 7, 8, 9, 10):
        entry, helper, *more = calls(side, (op, 1, 1))
        assert linked[entry] == [helper]
        assert linked[helper] == more[:1]


def builds(archive):
    shared = {}
    print("# Batch, borrowed write and output slot measurements")
    for n in LENGTHS:
        folder = archive / str(n)
        info = load(folder / "links.json")
        reference = load(MATCHED / "archive/reads" / str(n) / "links.json")
        assert info["sources"] == {k: run.hashes([v]) for k, v in SOURCES.items()}
        assert info["fixture"] == run.hashes(INPUTS)
        assert info["inputs"] == run.hashes(reads.BUILD_INPUTS)
        assert info["lock"] == {"develop.lock": sha256(reads.lockfile().encode()).hexdigest()}
        assert info["cache"]["bytes"] == 92 and info["jobs"] == "3"
        assert info["flags"] == run.FLAGS and info["san"] == measure.SAN
        assert info["listings"] == run.hashes(folder.glob("*.txt"))
        for key in ("rustc", "cargo", "flags", "jobs", "lock"):
            assert info[key] == reference[key]
        for key in ("cc", "ld", "gdb", "libc", "kernel", "python", "model", "cache"):
            assert shared.setdefault(key, info[key]) == info[key]
        print(f"\n## {n} source bytes\n")
        print("| Build | Loaded SHA-256 | Batch | Borrow | Update | Live | Vacant |")
        print("|---|---|---|---|---|---|---|")
        for side, pin in PINS.items():
            build = info[side]
            assert build["revision"] == pin
            assert build["source_root"] == info["legacy"]["source_root"]
            assert build["source_root"]["bytes"] == n
            assert build["layout"] == [40, 8, 0, 8, 16, 24, 32]
            for key in ("revision", "profiles", "linker", "cargo"):
                assert build[key] == reference[side][key]
            abi = "legacy" if side == "legacy" else "develop"
            assert shared.setdefault(("probe", abi), build["probe"]) == build["probe"]
            for name, data in zip(SHARED[:2], measure.snapshots(abi, PINS[abi]), strict=True):
                assert build["sha256"][name] == sha256(data).hexdigest()
            for group in GROUPS:
                verify_client(build, side, group, shared)
            symbols = build["symbols"]
            verify_symbols(folder, side, symbols)
            cells = []
            for ops in GROUPS.values():
                for op in ops:
                    addr, size = symbols["Vec.clone" if op == 4 else "rust." + run.OPS[op][8:]]
                    cells.append(f"0x{addr} ({size})")
            print(f"| {side} | {build['sha256'][run.LIB]} | " + " | ".join(cells) + " |")


def check_counts(folder):
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,side,repeat,alloc,realloc,bytes,free".split(",")
        for case, side, repeat in recover.counts():
            row = next(rows)
            assert row[:5] == [*recover.key(case), side, str(repeat)]
            assert list(map(int, row[5:])) == expected(side, case)
        assert next(rows, None) is None


def read(folder):
    check_counts(folder)
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(",")
        for case, r, slot, side in recover.schedule():
            row = next(rows)
            assert row[:6] == [*recover.key(case), str(r), str(slot), side]
            count, wall, cpu, total = map(int, row[6:])
            assert min(count, wall, cpu) > 0 and count.bit_count() == 1
            checksum = {4: 120, 7: 0, 8: 0, 9: 55, 10: 55}[case[0]]
            assert total == count * checksum
            samples.setdefault((case, r, side), []).append((wall / count, cpu / count))
        assert next(rows, None) is None
    return samples


def window_status(window, cpu):
    start, end = window["start"], window["end"]
    cores = start["ticks"].keys()
    assert len(cores) == 2 and f"cpu{cpu}" in cores and cores == end["ticks"].keys()
    assert start["utc"] < end["utc"]
    preflight = window["preflight"]
    assert preflight
    previous = ""
    for i, check in enumerate(preflight):
        before, after = check["start"], check["end"]
        assert before["ticks"].keys() == after["ticks"].keys() == cores
        assert previous <= before["utc"] < after["utc"] <= start["utc"]
        previous = after["utc"]
        assert (max(busy(check, c) for c in cores) < 10) == (i == len(preflight) - 1)
    return eligible(dict(window, cpu=cpu))


def interrupted(folder, attempts):
    """The interrupted process left only its count rows and an empty timing file."""
    partial = folder / "batch-interrupted"
    if not partial.exists():
        return
    record = load(partial / "partial.json")
    assert set(record["sha256"]) == {"counts.csv", "samples.csv"}
    assert record["sha256"] == run.hashes(partial.glob("*.csv"))
    assert not (partial / "samples.csv").read_bytes()
    check_counts(partial)
    created = datetime.fromisoformat(record["created_utc"])
    after, = [i for i, (a, b) in enumerate(zip(attempts, attempts[1:]), 1)
              if datetime.fromisoformat(a["end"]["utc"]) < created
              < datetime.fromisoformat(b["preflight"][0]["start"]["utc"])]
    print(f"\n### {folder.name} batch interruption after series {after} (excluded)\n")
    print(f"Empty timing file created at {created.isoformat()}. Only allocation counts survived.")


def audit_group(folder, group, shared, intervals):
    info = load(folder / "links.json")
    dest = folder / group
    meta = load(dest / "provenance.json")
    assert meta["group"] == group and meta["rounds"] == 16 and meta["ms"] == 100
    assert meta["links"] == run.hashes([folder / "links.json"])
    assert meta["artifacts"] == {s: info[s][group]["sha256"] for s in PINS}
    cpu = meta["cpu"]
    assert shared.setdefault("cpu", cpu) == cpu
    attempts = meta["windows"]
    assert {p.name for p in dest.iterdir()} == {
        "provenance.json", *(str(i + 1) for i in range(len(attempts)))}
    selected = []
    workloads = cases(group)
    if group == "batch":
        interrupted(folder, attempts)
    for i, window in enumerate(attempts, 1):
        assert len(selected) < 2
        attempt = dest / str(i)
        assert set(window["sha256"]) == {"counts.csv", "samples.csv"}
        assert window["sha256"] == run.hashes(attempt.iterdir())
        start, end = window["start"], window["end"]
        quiet = window_status(window, cpu)
        first = window["preflight"][0]["start"]["utc"]
        if i > 1:
            assert attempts[i - 2]["end"]["utc"] <= first
        intervals.append((first, end["utc"], group))
        status = "quiet" if quiet else "excluded"
        print(f"\n### {folder.name} {group} series {i} ({status})\n")
        activity = ", ".join(f"{c} {busy(window, c):.2f}% busy" for c in start["ticks"])
        print(f'{start["utc"]} to {end["utc"]}, {activity}')
        path = f"archive/{folder.name}/{group}"
        print(f"\n[Timings]({path}/{i}/samples.csv) · [Counts]({path}/{i}/counts.csv) · "
              f"[Host and hashes]({path}/provenance.json)")
        samples = read(attempt)
        if quiet:
            selected.append(samples)
        replay.table()
        for case in workloads:
            for base in BASES:
                print(f"| {base} → trial ", end="")
                recover.report(samples, case, base, "trial")
    assert len(selected) == 2
    for case in workloads:
        for base in BASES:
            a, b = [outcome(s, case, base, "trial") for s in selected]
            result = a if a == b else "inconclusive"
            yield (folder.name, recover.key(case)[0][8:], "text" if case[2] else "null",
                   base, a, b, result)


def audit(archive):
    builds(archive)
    print("\n## Direct comparisons\n")
    print("B is the inline trial. Positive is slower. Clears applies to one attempt.")
    shared, intervals, results = {}, [], []
    for group in GROUPS:
        for n in LENGTHS:
            results.extend(audit_group(archive / str(n), group, shared, intervals))
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    order = [list(GROUPS).index(group) for _, _, group in intervals]
    assert order == sorted(order)
    assert len(results) == 40
    print("\n## Both quiet series\n")
    print("| Bytes | Operation | Label | Baseline | First | Second | Result |")
    print("|---:|---|---|---|---|---|---|")
    for row in results:
        print("| " + " | ".join(row) + " |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("prepare", "sample", "replay"), nargs="?", default="replay")
    parser.add_argument("root", type=Path, nargs="?", default=HERE)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    root = args.root.resolve()
    measure.clean_environment()
    if args.step == "prepare":
        for length in LENGTHS:
            prepare(root, length)
    elif args.step == "sample":
        builds(root / "archive")
        sample(root, args.cpu)
    else:
        audit(root / "archive")

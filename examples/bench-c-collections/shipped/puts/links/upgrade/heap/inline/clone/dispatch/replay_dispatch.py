"""Audit the frozen ordinary links and reproduce the two-baseline decisions."""
import argparse
import csv
from datetime import datetime, timedelta
from hashlib import sha256
from pathlib import Path
import re
import tempfile

from collect_dispatch import (BUILD, BUILDER, CHECKS, CLIENTS, HERE, HINT, INPUTS,
                              LENGTHS, PINS, SHARED, busy, candidate, configure,
                              eligible, linked, load, lockfile, measure, recover, run, series)
from audit_clone import outcome, replay

BASELINES = ("legacy", "develop")
COUNTS = {"take": [[1, 0, 40, 1], [3, 0, 78, 3]],
          "ids": [[0] * 4] * 2, "weighted": [[0] * 4] * 2}
SUMS = {"take": (0, 0), "ids": (120, 120), "weighted": (2312, 4080)}


def locations(lines, side):
    # Compare normalized shapes, sizes and resolved call offsets with the
    # earlier release listing. Report actual addresses at both source lengths.
    prior = (HERE.parent / "release/entries.txt").read_text()
    tag = dict(legacy="A", develop="B", trial="D")[side]
    section = prior.split(f"\n{tag} c\n")[1].split(" kotlin\n")[0]
    expected = [line.split()[1:] for line in section.splitlines()
                if re.search(r"  (c|rust)\.(put_by_take|callback_vec)\b", line)]
    assert len(lines) == 4 and [line.split()[1:] for line in lines] == expected
    return {line.split()[3]: int(line.split()[0], 16) for line in lines}


def check_client(record, client, abi, shared):
    item = record[client]
    hashes = item["sha256"]
    assert set(hashes) == set(series.ARTIFACTS)
    for name in SHARED:
        assert hashes[name] == record["sha256"][name]
    extra = ["single", "single_san"] if client == "weighted" else []
    assert item["checks"] == CHECKS + extra
    assert set(item["probes"]) == {"san_count", *extra}
    assert item["counts"]["count"] == item["counts"]["san_count"] == COUNTS[client]
    if client == "weighted":
        for kind in ("time", "count"):
            assert hashes[kind] == record["sha256"][kind]
    for key in ("sha256", "probes"):
        for name, digest in item[key].items():
            assert re.fullmatch("[0-9a-f]{64}", digest)
            if name != run.LIB:
                assert shared.setdefault((abi, client, name), digest) == digest
    _, symbol, op, _ = CLIENTS[client]
    code = item["linked"]
    assert shared.setdefault((abi, client, "linked"), code) == code
    assert code["body"][0].endswith(f" <{symbol}>:")
    entry = ("" if abi == "legacy" else "labelled_") + run.OPS[op]
    assert item["loaded"] == dict(symbol=entry, sha256=hashes[run.LIB])
    assert code["calls"] and all(line.endswith(f"<{entry}>") for line in code["calls"])
    if client == "take":
        assert any(line in "\n".join(code["body"]) for line in code["calls"])


def builds(folder, n, shared):
    info = load(folder / "links.json")
    prior = load(BUILDER / "archive/reads" / str(n) / "links.json")
    assert info["inputs"] == run.hashes(BUILD)
    assert info["inspection"] == run.hashes([Path(linked.__file__)])
    assert info["fixture"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": sha256(lockfile().encode()).hexdigest()}
    assert info["cache"]["bytes"] == 92
    for name in ("jobs", "cargo", "rustc", "flags", "san"):
        assert info[name] == prior[name]
    for name in ("cache", "cc", "ld", "kernel", "libc", "python", "model"):
        assert shared.setdefault(name, info[name]) == info[name]
    print("\n| Build | C take | Rust take | C batch | Rust batch | Loaded SHA-256 |")
    print("|---|---|---|---|---|---|")
    for side, pin in PINS.items():
        record = info[side]
        assert record["revision"] == pin and record["source_root"]["bytes"] == n
        assert record["source_root"] == info["legacy"]["source_root"]
        for name in ("linker", "cargo", "profiles"):
            assert record[name] == prior[side][name]
        assert record["layout"] == [40, 8, 0, 8, 16, 24, 32]
        abi = "legacy" if side == "legacy" else "develop"
        for name, data in zip(SHARED[:2], measure.snapshots(abi, pin), strict=True):
            assert record["sha256"][name] == sha256(data).hexdigest()
        for client in CLIENTS:
            check_client(record, client, abi, shared)
        loc = locations(record["entries"], side)
        print(f"| {side} | {loc['c.put_by_take']:#x} | {loc['rust.put_by_take']:#x} | "
              f"{loc['c.callback_vec']:#x} | {loc['rust.callback_vec']:#x} | {record['sha256'][run.LIB]} |")
    return info


def check_counts(folder, client):
    with (folder / "counts.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,side,repeat,alloc,realloc,bytes,free".split(",")
        for case, side, repeat in recover.counts():
            row = next(rows)
            assert row[:5] == [*recover.key(case), side, str(repeat)]
            assert list(map(int, row[5:])) == COUNTS[client][case[2]]
        assert next(rows, None) is None


def read(folder, client):
    check_counts(folder, client)
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == "op,n,label,round,slot,side,calls,wall_ns,cpu_ns,sum".split(",")
        for case, r, slot, side in recover.schedule():
            row = next(rows)
            assert row[:6] == [*recover.key(case), str(r), str(slot), side]
            calls, wall, cpu, total = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and calls & (calls - 1) == 0
            assert total == calls * SUMS[client][case[2]]
            samples.setdefault((case, r, side), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def check_activity(before, window, cpu):
    cpus = window["start"]["ticks"].keys()
    assert len(cpus) == 2 and f"cpu{cpu}" in cpus
    for w in (before, window):
        assert cpus == w["start"]["ticks"].keys() == w["end"]["ticks"].keys()
        assert w["start"]["utc"] < w["end"]["utc"]
    start, end = [datetime.fromisoformat(before[k]["utc"]) for k in ("start", "end")]
    assert end - start >= timedelta(seconds=5)
    assert before["end"]["utc"] <= window["start"]["utc"]
    assert all(busy(before, c) < 10 for c in cpus)
    for c in cpus:
        assert all(x <= y for x, y in zip(before["end"]["ticks"][c], window["start"]["ticks"][c], strict=True))
    return eligible(dict(window, cpu=cpu))


def group(folder, client, info, shared, intervals):
    configure(client)
    path = folder / client
    meta = load(path / "provenance.json")
    assert meta["client"] == client and meta["rounds"] == 16 and meta["ms"] == 100
    assert meta["sampler"] == meta["fixture"] == info["fixture"]
    assert meta["links"] == run.hashes([folder / "links.json"])
    assert series.artifacts(meta) == {s: info[s][client]["sha256"] for s in PINS}
    cpu = meta["cpu"]
    assert shared.setdefault("cpu", cpu) == cpu
    attempts = meta["windows"]
    assert {p.name for p in path.iterdir()} == {"provenance.json", *map(str, range(1, len(attempts) + 1))}
    accepted = []
    for index, window in enumerate(attempts, 1):
        assert len(accepted) < 2
        partial = folder / f"{client}-interrupted"
        if index == 2 and partial.exists():
            check_counts(partial, client)
            assert (partial / "samples.csv").read_bytes() == b""
            header, *progress = (partial / "progress.txt").read_text().splitlines()
            assert header == f"{client} {folder.name} attempt {index}"
            order = [" ".join([str(r), *recover.key(case)])
                     for case, r, slot, _ in recover.schedule() if slot == 0]
            assert 0 < len(progress) < len(order) and progress == order[:len(progress)]
            print(f"\n### {client} interrupted before completion (excluded)")
            print("\nOnly counts and launch progress survived. No timing rows. Attempt 2 starts anew.")
        dest = path / str(index)
        assert {p.name for p in dest.iterdir()} == {"counts.csv", "samples.csv", "before.json"}
        assert window["sha256"] == run.hashes(dest.glob("*.csv"))
        assert window["artifacts"] == series.artifacts(meta)
        start, end = window["start"], window["end"]
        before = load(dest / "before.json")
        quiet = check_activity(before, window, cpu)
        intervals.append((before["start"]["utc"], end["utc"]))
        status = "quiet" if quiet else "excluded"
        print(f"\n### {client} attempt {index} ({status})")
        activity = ", ".join(f"{c} {busy(window, c):.2f}% busy" for c in start["ticks"])
        print(f'\n{start["utc"]} to {end["utc"]}, {activity}')
        samples = read(dest, client)
        if quiet:
            accepted.append(samples)
        replay.table()
        for case in recover.CASES:
            for a in BASELINES:
                print(f"| {a} → trial ", end="")
                recover.report(samples, case, a, "trial")
    assert len(accepted) == 2
    for case in recover.CASES:
        for a in BASELINES:
            first, second = [outcome(s, case, a, "trial") for s in accepted]
            yield (folder.name, client, "text" if case[2] else "null", a, first, second,
                   first if first == second else "inconclusive")


def audit(archive, links_only=False):
    with tempfile.TemporaryDirectory() as tmp:
        assert candidate(Path(tmp)) == HINT
    shared, intervals, decisions = {}, [], []
    print("# Repeated transfers and batch dispatch\n\nPositive means slower on trial. Clears applies to one attempt.")
    assert {p.name for p in archive.iterdir()} == set(map(str, LENGTHS))
    for n in LENGTHS:
        print(f"\n## {n} source bytes")
        folder = archive / str(n)
        info = builds(folder, n, shared)
        if not links_only:
            for client in CLIENTS:
                decisions.extend(group(folder, client, info, shared, intervals))
    if links_only:
        return
    intervals.sort()
    assert all(a[1] <= b[0] for a, b in zip(intervals, intervals[1:]))
    print("\n## Both quiet series\n")
    print("| Bytes | Caller | Label | Baseline | First | Second | Trial |")
    print("|---:|---|---|---|---|---|---|")
    for row in decisions:
        print("| " + " | ".join(row) + " |")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", nargs="?", type=Path, default=HERE / "archive")
    parser.add_argument("--links-only", action="store_true")
    args = parser.parse_args()
    audit(args.archive, args.links_only)

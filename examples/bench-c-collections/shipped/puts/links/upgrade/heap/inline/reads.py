"""Repeat the null single-row read on its own after the busy control window."""
import argparse
import csv
from pathlib import Path

import controls
from controls import HERE, LENGTHS, SIDES, eligible, load, measure, run, study, verify
from experiment import diagnostics
import replay

GET = (2, 1, 0)


def inspect(root):
    # Follow the successful path for a present row with an absent label.
    for n in LENGTHS:
        info = load(root / "results" / str(n) / "links.json")
        for side in SIDES:
            lib = root / str(n) / side / run.LIB
            assert run.hashes([lib])[run.LIB] == info[side]["sha256"][run.LIB]
            name = "labelled_storage_get"
            record = info[side]["nearby"][name]
            start = int(record["address"], 16)
            print(f"{n} {side} {name} at {start:#x}, {record['size']} bytes")
            code = list(diagnostics.instructions(lib, name))
            assert code[0][0] == start and sum(len(raw) for _, raw, _ in code) == record["size"]
            branches = 0
            target = start
            for pc, raw, asm in code:
                if pc < target:
                    continue
                print(f"  {pc:x} +{pc-start:03x}  {raw.hex():18} {asm}")
                if asm.startswith("je "):
                    branches += 1
                    if branches == 2:
                        target = int(asm.split()[1], 16)
                if asm == "ret":
                    break
                assert not asm.startswith("call")
            assert branches == 2 and asm == "ret"


def schedule():
    for r in range(16):
        order = SIDES if r % 2 == 0 else SIDES[::-1]
        for slot, side in enumerate(order + order[::-1]):
            yield "storage", *GET, side, r, slot


def sample(root, cpu):
    # Reuse the control runner on the frozen clients, with its own attempt log.
    dest = root / "reads"
    dest.mkdir(exist_ok=True)
    for n in LENGTHS:
        folder = dest / "checks" / str(n)
        folder.mkdir(parents=True, exist_ok=True)
        for file in ("checks.json", "counts.csv"):
            src = root / "checks" / str(n) / file
            if not (folder / file).exists():
                (folder / file).symlink_to(src)
            assert src.samefile(folder / file)
    for name in ("results", *map(str, LENGTHS)):
        if not (dest / name).exists():
            (dest / name).symlink_to(root / name)
        assert (dest / name).samefile(root / name)
    original = controls.schedule
    try:
        controls.schedule = schedule
        controls.sample(dest, cpu)
    finally:
        controls.schedule = original


def report(folder, n, cases, order, expected):
    accepted = 0
    attempts = load(folder / "series.json")
    assert attempts
    assert set(folder.glob("[0-9]*.csv")) == {folder / f"{i+1}.csv" for i in range(len(attempts))}
    for i, item in enumerate(attempts, 1):
        file = folder / f"{i}.csv"
        assert accepted < 2 and item["raw"] == run.hashes([file])
        accepted += eligible(item)
        status = "quiet" if eligible(item) else "excluded"
        kind = "reads" if expected else "pilot"
        print(f"\n## {n} {kind} series {i} ({status})")
        activity = ", ".join(f"{c} {controls.busy(item, c):.2f}% busy" for c in item["start"]["ticks"])
        print(f'\n{item["start"]["utc"]} to {item["end"]["utc"]}, {activity}')
        samples = {}
        with file.open() as f:
            rows = csv.DictReader(f)
            assert rows.fieldnames == controls.HEADER + ["round", "slot", "calls", "wall_ns", "cpu_ns", "sum"]
            for fields in order():
                row = list(next(rows).values())
                assert row[:7] == list(map(str, fields))
                client, op, size, label, side, r, slot = fields
                case = op, size, label
                calls, wall, cpu, total = map(int, row[7:])
                value = {"storage": measure.verify.storage_sum(*case),
                         "weighted": measure.compare.checksum(*case),
                         "ids": 55 if size == 1 else 120}[client]
                assert min(calls, wall, cpu) > 0 and total == calls * value
                samples.setdefault(client, {}).setdefault((case, r, side), []).append(
                    (wall / calls, cpu / calls))
            assert next(rows, None) is None
        replay.table()
        for client, *case in cases:
            print(f"| {client} ", end="")
            study.recover.report(samples[client], tuple(case), *SIDES)
    assert accepted == expected


def audit(archive, fresh=False):
    print("# Single-row C reads without labels")
    print("\nA is develop and B adds the writer hint. Positive means slower on B.")
    for n in LENGTHS:
        dest = archive / "checks" / str(n)
        verify(dest, archive / "results" / str(n) / "links.json")
        folder = archive / "reads" / "checks" / str(n) if fresh else dest / "reads"
        report(folder, n, [("storage", *GET)], schedule, 2)
    if not fresh:
        report(archive / "checks/106/pilot", 106, controls.CASES, controls.schedule, expected=0)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--audit", type=Path)
    mode.add_argument("--inspect", type=Path)
    mode.add_argument("--sample", type=Path)
    parser.add_argument("--cpu", type=int, default=3)
    args = parser.parse_args()
    if args.inspect:
        inspect(args.inspect)
    elif args.sample:
        measure.clean_environment()
        sample(args.sample.resolve(), args.cpu)
    else:
        audit(args.audit or HERE, fresh=args.audit is not None)

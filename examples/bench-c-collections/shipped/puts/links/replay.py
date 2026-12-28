"""Audit the archived release and diagnostic runs and regenerate the tables."""
import argparse
import csv
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import re
import sys

import diagnostics
from study import CASES, COUNTS, HEADER, HERE, INPUTS, PINS, counts, measure, recover, run, schedule

PAIRS = {"pins": [], "ubuntu": [32, 0], "upstream": [16, 48, 32, 0]}


def table():
    print("\n| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | "
          "Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |")
    print("|---|---|---|" + "---:|" * 9 + "---|")


def review():
    # The review puts A1 A2 B1 B2 in columns even for BAAB.
    rows = iter(line.split() for line in sys.stdin if re.match(r"^[123] \d+ \d+/", line))
    table()
    for series in range(1, 4):
        samples = {}
        for r in range(16):
            s, index, *values = next(rows)
            assert (int(s), int(index)) == (series, r) and len(values) == 4
            for side, triplet in zip(("A", "A", "B", "B"), values):
                calls, wall, cpu = map(int, triplet.split("/"))
                samples.setdefault((CASES[0], r, side), []).append((wall / calls, cpu / calls))
        print(f"| Review {series} ", end="")
        recover.report(samples, CASES[0], "A", "B")
    assert next(rows, None) is None


def read(folder, offsets, label_bytes=13):
    if not offsets:
        with (folder / "counts.csv").open() as f:
            rows = csv.reader(f)
            assert next(rows) == COUNTS
            for (_, n, label), side, repeat in counts():
                blocks = int(n > 0) + 32 * label
                requested = n * (40 + (24 + label_bytes) * label)
                expected = (n, label, side, repeat, blocks, 0, requested, blocks)
                assert next(rows) == list(map(str, expected))
            assert next(rows, None) is None
    samples = {}
    with (folder / "samples.csv").open() as f:
        rows = csv.reader(f)
        assert next(rows) == HEADER
        for case, fields in schedule(offsets):
            row = next(rows)
            assert row[:6] == list(map(str, fields))
            calls, wall, cpu, checksum = map(int, row[6:])
            assert min(calls, wall, cpu) > 0 and checksum == 0 and calls.bit_count() == 1
            r, slot, label, side, offset, entry = fields
            key = (side, offset, entry) if offsets else side
            samples.setdefault((case, r, key), []).append((wall / calls, cpu / calls))
        assert next(rows, None) is None
    return samples


def activity(folder, cpu, offsets):
    with (folder / "host.csv").open() as f:
        reader = csv.DictReader(f)
        rows = list(reader)
    assert len(rows) == 1 + recover.ROUNDS * (1 if offsets else 2)
    assert all(a["utc"] <= b["utc"] for a, b in zip(rows, rows[1:]))
    first, last = rows[0], rows[-1]
    cpus = [s for s in first if re.fullmatch("cpu[0-9]+", s)]
    assert f"cpu{cpu}" in cpus
    result = []
    for key in cpus:
        ticks = int(last[key]) - int(first[key])
        idle = int(last[key + "_idle"]) - int(first[key + "_idle"])
        result.append(f"{key} {100 * (1 - idle / ticks):.2f}% busy")
    print(f'\n{first["utc"]} to {last["utc"]}, {", ".join(result)}')
    return first["utc"], last["utc"]


def comparisons(offsets):
    # The first client in each pair runs first in even rounds.
    for i in range(0, len(offsets), 2):
        a, b = offsets[i:i+2]
        for kind in ("time", "direct"):
            for x, y in product((a, b), repeat=2):
                yield ("legacy", x, kind), ("develop", y, kind)
            for side in PINS:
                yield (side, a, kind), (side, b, kind)
        for side, offset in product(PINS, (a, b)):
            yield (side, offset, "time"), (side, offset, "direct")


def check_build(info, name, trace):
    assert info["inputs"] == run.hashes(INPUTS)
    assert info["lock"] == {"develop.lock": sha256(measure.lockfile().encode()).hexdigest()}
    assert info["rounds"] == 16 and info["ms"] == 100
    assert info["flags"] == run.FLAGS and info["san"] == measure.SAN
    assert "1.93.1" in info["rustc"] and "1.93.1" in info["cargo"]
    for tool in ("rustc", "cargo"):
        assert ("source tarball" in info[tool]) == (name == "ubuntu")
    for side, rev in PINS.items():
        record = info[side]
        assert record["revision"] == rev and record["profiles"] == info["legacy"]["profiles"]
        assert record["linker"] == (info["ld"] if name == "ubuntu" else "LLD 21.1.8")
        assert "--locked" in record["cargo"] and "--release" in record["cargo"]
        for kind in ("generator", "library"):
            profile = record["profiles"][kind]
            assert profile["opt_level"] == "3" and not profile["debug_assertions"]
        for file, data in zip(("bindings.h", "bindings.rs"), measure.snapshots(side, rev)):
            assert record["sha256"][file] == sha256(data).hexdigest()
        assert "ASan+UBSan+leaks" in record["checks"]
        if side == "develop":
            assert "mixed-san" in record["checks"]
        writer = trace[side]["normal"]
        targets = writer["targets"]
        assert writer["load"] == ("4c8d2d" if name == "ubuntu" else "4c8b2d")
        assert targets["0x46"].endswith("__rust_alloc")
        assert targets["0x17d"].endswith("__rust_dealloc")
        assert "String" in targets["0x110"] and "clone" in targets["0x110"]
        assert "drop_in_place" in targets["0x24f"] and targets["0x257"] == "_Unwind_Resume@plt"
        for pc, symbol in targets.items():
            if pc != "0x24f":
                assert symbol == trace["legacy"]["normal"]["targets"][pc]
        assert set(trace[side]["writers"]) == set(map(str, PAIRS[name]))
    diagnostics.validate(trace)
    assert trace["scripts"] == run.hashes([HERE / "link.py", HERE / "diagnostics.py"])


def replay(root):
    print("# Paired 16-row slice writes")
    print("\nPositive means B took longer. Each row applies the rule to one series.")
    print("A probe name gives ABI, writer offset and generated (time) or direct entry.")
    windows = []
    builds = {}
    traces = {}
    for name, offsets in PAIRS.items():
        out = root / name
        trace = traces[name] = json.loads((out / "trace.json").read_text())
        info = builds[name] = json.loads((out / "normal/provenance.json").read_text())
        check_build(info, name, trace)
        positions = [int(trace[s]["normal"]["writer"], 16) % 64 for s in PINS]
        print(f"\n## {name} normal writer offsets {positions[0]} / {positions[1]}")
        if root == HERE / "results":
            assert positions == ([16, 48] if name == "pins" else [32, 0])
        for group in (["normal", "probe"] if offsets else ["normal"]):
            probe = group == "probe"
            data = json.loads((out / group / "provenance.json").read_text())
            if probe:
                assert data["offsets"] == offsets
                assert data["trace"] == run.hashes([out / "trace.json"])
                assert all(data[k] == v for k, v in info.items() if k != "windows")
                for side, offset in product(PINS, offsets):
                    files = data["controls"][side][str(offset)]
                    assert files["time"] == info[side]["sha256"]["time"]
                    assert files["direct"] == data["controls"][side][str(offsets[0])]["direct"]
                    assert set(files) == {"time", "direct", run.LIB, "order.ld"}
            assert len(data["windows"]) >= 2
            assert {p.name for p in (out / group).iterdir() if p.is_dir()} == {
                str(i + 1) for i in range(len(data["windows"]))
            }
            for i, hashes in enumerate(data["windows"], 1):
                folder = out / group / str(i)
                assert hashes == run.hashes(folder.glob("*.csv"))
                print(f"\n### {name} {group} {i}")
                windows.append(activity(folder, data["cpu"], probe))
                samples = read(folder, offsets if probe else [])
                table()
                if probe:
                    for a, b in comparisons(offsets):
                        print(f"| {' '.join(map(str, a))} → {' '.join(map(str, b))} ", end="")
                        recover.report(samples, CASES[0], a, b)
                else:
                    for case in CASES:
                        print("| legacy → develop ", end="")
                        recover.report(samples, case, *run.SIDES)
    windows.sort()
    assert all(a[1] <= b[0] for a, b in zip(windows, windows[1:]))
    for side in PINS:
        assert builds["pins"][side]["sha256"]["time"] == builds["upstream"][side]["sha256"]["time"]
        assert len({t[side]["caller_text"] for t in traces.values()}) == 1
        assert traces["pins"][side]["normal"]["targets"] == traces["upstream"][side]["normal"]["targets"]
        assert len({t[side]["normal"]["common"] for t in traces.values()}) == 1


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("enable assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--review", action="store_true", help="read the original review on stdin")
    parser.add_argument("archive", type=Path, nargs="?", default=HERE / "results")
    args = parser.parse_args()
    if args.review:
        review()
    else:
        replay(args.archive)

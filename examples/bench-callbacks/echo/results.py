"""Export raw comparison logs and replay the adjacent pairs from the CSV."""
import argparse
import csv
import json
from math import sqrt
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
CASES = dict(echo=80000, payloadNull=80000, payloadString=80000, batchNull=5000, batchString=5000)
LONG = dict(echo=1600000)
HEADER = "suite series block attempt position build case calls sink".split() + [
    f"ns{i}" for i in range(1, 10)
]


def export(root, directory):
    artifacts = None
    with (directory / "activity.csv").open("x") as activity, (directory / "raw.csv").open("x") as raw:
        host = csv.writer(activity, lineterminator="\n")
        data = csv.writer(raw, lineterminator="\n")
        data.writerow(HEADER)
        for group in sorted(root.glob("*-*/host.csv"), key=lambda p: p.stat().st_mtime):
            suite, first = group.parent.name.split("-")
            rows = csv.reader(group.read_text().splitlines())
            header = next(rows)
            if activity.tell() == 0:
                host.writerow(["suite", *header])
            for row in rows:
                host.writerow([suite, *row])
                series, block, attempt, order = row[:4]
                dest = group.parent / f"{series}-{block}-{attempt}"
                if suite == "short":
                    calls = dest / "calls"
                    meta = json.loads((calls / "results.json").read_text())
                    if artifacts is None:
                        artifacts = meta["variants"]
                        print(json.dumps(artifacts, indent=2))
                    assert meta["variants"] == artifacts
                    assert meta["operations_per_batch"] == CASES
                    assert meta["heap"] == ["-Xms256m", "-Xmx256m"]
                    assert (meta["warmup"], meta["batches"], meta["jvms"]) == (10, 9, 2)
                    launches = (dest / "summary").read_text().splitlines()
                for pos, side in enumerate(order):
                    key = [suite, series, block, attempt, pos + 1, side]
                    if suite == "long":
                        ns = (dest / f"{pos}-{side}").read_text().splitlines()
                        data.writerow([*key, "echo", LONG["echo"], "", *ns])
                        continue
                    trial = pos // 2
                    assert launches[pos] == f"JVM round {trial + 1}/2: {side}"
                    lines = (calls / f"run-{trial}-{side}.log").read_text().splitlines()
                    assert lines.pop() == "SINK,4750000"
                    assert len(lines) == 9 * len(CASES)
                    samples = {case: [] for case in CASES}
                    for i, line in enumerate(lines):
                        batch, slot = divmod(i, len(CASES))
                        case = list(CASES)[slot if batch % 2 == 0 else -1 - slot]
                        tag, name, count, ns = line.split(",")
                        assert (tag, name, int(count)) == ("BENCH", case, CASES[case])
                        samples[name].append(int(ns))
                    for case, ns in samples.items():
                        n = CASES[case]
                        expected = meta["samples_ns_per_call"][side][case]
                        assert [t / n for t in ns] == expected[9 * trial:9 * (trial + 1)]
                        assert median(ns) / n == meta["per_jvm_median_ns_per_call"][side][case][trial]
                        data.writerow([*key, case, n, 4750000, *ns])


def replay(directory):
    groups = {}
    with (directory / "raw.csv").open() as stream:
        data = csv.reader(stream)
        assert next(data) == HEADER
        for row in csv.DictReader((directory / "activity.csv").read_text().splitlines()):
            suite = row["suite"]
            series, block, attempt = (int(row[k]) for k in ("series", "block", "attempt"))
            order = "ABBA" if (series + block) % 2 == 0 else "BAAB"
            assert row["order"] == order
            duration, used, host, pinned, sibling, peak = (
                float(row[k]) for k in "seconds child_cpu host pinned sibling peak".split())
            quiet = host - used / duration <= 1 and pinned - used / duration <= .05 and sibling <= .10 and peak <= 3
            assert int(row["quiet"]) == quiet
            cases = CASES if suite == "short" else LONG
            times = {side: [] for side in "AB"}
            for position, side in enumerate(order, 1):
                for case, n in cases.items():
                    raw = next(data)
                    key = [suite, series, block, attempt, position, side, case, n, 4750000 if suite == "short" else ""]
                    assert raw[:9] == list(map(str, key))
                    ns = list(map(int, raw[9:]))
                    assert len(ns) == 9 and min(ns) > 0
                    if case == "echo":
                        times[side].append(median(ns) / n)
            if quiet:
                blocks = groups.setdefault((suite, series), [])
                assert len(blocks) + 1 == block
                blocks.append((order, times))
        assert next(data, None) is None
    return groups


def spread(values):
    return f"{median(values):.3f} [{min(values):.3f}, {max(values):.3f}]"


def summarize(name, blocks):
    changes = {"A": [], "B": []}
    repeats = {"A": [], "B": []}
    scores = []
    for order, times in blocks:
        ratios = [b / a for a, b in zip(times["A"], times["B"])]
        scores.append(100 * (sqrt(ratios[0] * ratios[1]) - 1))
        for first, ratio in zip(order[::2], ratios):
            changes[first].append(100 * (ratio - 1))
        for side, (first, second) in times.items():
            repeats[side].append(100 * abs(second / first - 1))
    cells = [name, *(spread([v for _, t in blocks for v in t[s]]) for s in "AB"),
             spread(changes["A"] + changes["B"])]
    for values in changes.values():
        cells.append(f"{median(values):+.3f} ({sum(v < 0 for v in values)}/{len(values)})")
    print(" | ".join([*cells, *map(spread, repeats.values())]))
    if len(scores) in (16, 32):
        rank = {16: 4, 32: 10}[len(scores)]
        print("Block median and interval", median(scores), sorted(scores)[rank - 1], sorted(scores)[-rank])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--isolate", action="store_true", help="four blocks with the same native library")
    parser.add_argument("--export", type=Path, help="directory with the original logs")
    parser.add_argument("directory", nargs="?", type=Path, default=HERE)
    args = parser.parse_args()
    if args.export:
        export(args.export, args.directory)
    groups = replay(args.directory)
    if args.isolate:
        assert list(groups) == [("short", 1)] and len(groups["short", 1]) == 4
        summarize("isolation", groups["short", 1])
        raise SystemExit
    for suite in ("short", "long"):
        combined = []
        for series in range(1, 5):
            if (suite, series) in groups:
                blocks = groups[suite, series]
                assert len(blocks) == 8
                summarize(f"{suite} {series}", blocks)
                combined.extend(blocks)
                if series % 2 == 0:
                    summarize(f"{suite} 1–{series}", combined)
        assert len(combined) in ((16, 32) if suite == "short" else (16,))

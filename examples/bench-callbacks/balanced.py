#!/usr/bin/env python3
"""Check and summarize balanced.csv or export a new run from compare.py logs."""
import argparse
import csv
import json
from math import comb, expm1, log
from pathlib import Path
from statistics import median

CASES = ("batchInNull", "batchInString", "batchOutNull", "batchOutString")
HEADER = ["series", "suite", "round", "position", "build", "case", "calls",
          "sink", *(f"ns{i}" for i in range(1, 10)), "median_ns_per_call"]


def schedule():
    for series in (1, 2):
        for suite, rounds, calls, cases in (
            ("isolated", 64, 50000, CASES[:1]),
            ("directions", 16, 5000, CASES),
        ):
            for r in range(1, rounds + 1):
                order = ("main", "develop") if (series + r) % 2 == 0 else ("develop", "main")
                for pos, build in enumerate(order + order[::-1], 1):
                    yield series, suite, r, pos, build, cases, calls


def export(root, dest):
    artifacts = None
    with dest.open("x", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(HEADER)
        for series, suite, r, pos, build, cases, calls in schedule():
            path = root / f"{series}-{suite}-{r}"
            trial = (pos - 1) // 2
            if pos == 1:
                result = json.loads((path / "results.json").read_text())
                if artifacts is None:
                    artifacts = result["variants"]
                    for source in artifacts.values():
                        build_info = source["build"]
                        assert not build_info["dirty"] and build_info["profile"] == "release"
                        assert not build_info["profile_environment"]
                assert result["variants"] == artifacts
                assert result["heap"] == ["-Xms256m", "-Xmx256m"]
                assert (result["warmup"], result["batches"], result["jvms"]) == (10, 9, 2)
                assert result["operations_per_batch"] == dict.fromkeys(cases, calls)
                launches = path.with_suffix(".log").read_text().splitlines()
            assert launches[pos - 1] == f"JVM round {trial + 1}/2: {build}"
            lines = (path / f"run-{trial}-{build}.log").read_text().splitlines()
            sink = lines.pop()
            assert sink == f"SINK,{19 * calls * len(cases)}"
            samples = {case: [] for case in cases}
            assert len(lines) == 9 * len(cases)
            for i, line in enumerate(lines):
                batch, index = divmod(i, len(cases))
                case = (cases if batch % 2 == 0 else cases[::-1])[index]
                tag, name, count, ns = line.split(",")
                assert (tag, name, int(count)) == ("BENCH", case, calls)
                samples[case].append(int(ns))
            for case, ns in samples.items():
                m = median(ns) / calls
                assert m == result["per_jvm_median_ns_per_call"][build][case][trial]
                start = trial * 9
                expected = result["samples_ns_per_call"][build][case][start:start + 9]
                assert [t / calls for t in ns] == expected
                writer.writerow([series, suite, r, pos, build, case, calls,
                                 sink.split(",")[1], *ns, m])


def read(path):
    groups = {}
    with path.open(newline="") as src:
        rows = csv.reader(src)
        assert next(rows) == HEADER
        for series, suite, r, pos, build, cases, calls in schedule():
            for case in cases:
                row = next(rows)
                assert len(row) == len(HEADER)
                assert row[:8] == list(map(str, (series, suite, r, pos, build, case,
                                                 calls, 19 * calls * len(cases))))
                samples = list(map(int, row[8:-1]))
                m = median(samples) / calls
                assert min(samples) > 0 and m == float(row[-1])
                rounds = groups.setdefault((suite, case, series), {})
                rounds.setdefault(r, []).append((build, m))
        assert next(rows, None) is None
    return groups


def interval(scores):
    ordered = sorted(scores)
    n = len(scores)
    k = max(rank for rank in range(1, n // 2 + 1)
            if 2 * sum(comb(n, i) for i in range(rank)) / 2**n <= 0.025)
    return ordered[k - 1], ordered[-k]


def percent(x):
    return f"{100 * expm1(x):+.3f}"


def spread(xs):
    return f"{median(xs):.2f} [{min(xs):.2f}, {max(xs):.2f}]"


def repeat_spread(times):
    return spread([100 * abs(b / a - 1) for a, b in zip(times[::2], times[1::2])])


def summarize(key, rounds, verbose):
    times = {"main": [], "develop": []}
    by_first = {"main": [], "develop": []}
    scores = []
    for r, launches in rounds.items():
        changes = []
        for pair in (launches[:2], launches[2:]):
            values = dict(pair)
            for name, value in pair:
                times[name].append(value)
            change = log(values["develop"] / values["main"])
            by_first[pair[0][0]].append(change)
            changes.append(change)
        scores.append(sum(changes) / 2)
        if verbose:
            print(*key, r, *map(percent, [*changes, scores[-1]]))
    lo, hi = interval(scores)
    omitted = [median(scores[:i] + scores[i + 1:]) for i in range(len(scores))]
    cells = [
        " ".join(map(str, key)),
        spread(times["main"]), spread(times["develop"]),
        f"{percent(median(scores))} [{percent(lo)}, {percent(hi)}]",
        f"{sum(x < 0 for x in scores)}/{len(scores)}",
        percent(median(by_first["main"])), percent(median(by_first["develop"])),
        f"[{percent(min(omitted))}, {percent(max(omitted))}]",
        repeat_spread(times["main"]), repeat_spread(times["develop"]),
    ]
    print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--export", type=Path, help="directory with the scheduled run logs")
    parser.add_argument("--rounds", action="store_true", help="also print each pair and round change")
    parser.add_argument("csv", type=Path, nargs="?", default=Path(__file__).with_suffix(".csv"))
    args = parser.parse_args()
    if not __debug__:
        parser.error("checks require Python assertions")
    if args.export:
        export(args.export, args.csv)
    groups = read(args.csv)
    print("| Suite, case, series | A ns | B ns | Change % [interval] | B faster | "
          "A first % | B first % | Omit one % | A repeat % | B repeat % |")
    print("| --- |" + " ---: |" * 9)
    for suite, cases in (("isolated", CASES[:1]), ("directions", CASES)):
        for case in cases:
            for series in (1, 2):
                key = (suite, case, series)
                summarize(key, groups[key], args.rounds)

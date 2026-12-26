"""Validate all JVM rows and print Markdown tables. Use --pairs for round details."""
import argparse
import csv
from math import expm1, log
from pathlib import Path
from statistics import median

from measure import HEADER, schedule, workload


def read(path, late, batch_only=False):
    _, cases, sink = workload(batch_only)
    groups = {}
    with path.open(newline="") as src:
        rows = csv.reader(src)
        assert next(rows) == HEADER
        for series, r, pos, side in schedule():
            for case, calls in cases.items():
                row = next(rows)
                assert len(row) == len(HEADER)
                expected = [series, r, pos, side, case, calls, sink]
                assert row[:7] == list(map(str, expected)), expected
                ns = list(map(int, row[7:-1]))
                value = median(ns) / calls
                assert min(ns) > 0 and value == float(row[-1])
                if late:
                    value = median(ns[2:]) / calls
                rounds = groups.setdefault((case, series), {})
                rounds.setdefault(r, []).append((side, value))
        assert next(rows, None) is None
    return groups


def pct(score):
    return f"{100 * expm1(score):+.2f}"


def summarize(case, series, rounds, pairs):
    times = {"A": [], "B": []}
    noise = {"A": [], "B": []}
    order = {"A": [], "B": []}
    scores = []
    for r, launches in rounds.items():
        changes = []
        for pair in (launches[:2], launches[2:]):
            values = dict(pair)
            for side, value in pair:
                times[side].append(value)
            change = log(values["B"] / values["A"])
            changes.append(change)
            order[pair[0][0]].append(change)
        score = sum(changes) / 2
        scores.append(score)
        for side, values in times.items():
            noise[side].append(100 * abs(values[-1] / values[-2] - 1))
        if pairs:
            print(case, series, r, "".join(s for s, _ in launches),
                  *map(pct, [*changes, score]))
    assert len(scores) == 16
    lo, hi = sorted(scores)[3], sorted(scores)[12]
    ab, ba = map(median, order.values())
    direction = "?"
    if min(lo, ab, ba) > 0:
        direction = "loss"
    elif max(hi, ab, ba) < 0:
        direction = "gain"
    cells = [case, str(series), *(f"{median(x):.2f}" for x in times.values()),
             f"{pct(median(scores))} [{pct(lo)}, {pct(hi)}]", pct(ab), pct(ba),
             *(f"{median(x):.2f} ({max(x):.2f})" for x in noise.values())]
    return direction, cells


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--batch-only", action="store_true",
                        help="expect just the two isolation cases and their sink")
    parser.add_argument("--pairs", action="store_true")
    parser.add_argument("--late", action="store_true",
                        help="post-hoc sensitivity check with batches 3 through 9")
    parser.add_argument("csv", type=Path, nargs="?",
                        default=Path(__file__).with_name("results.csv"))
    args = parser.parse_args()
    if not __debug__:
        parser.error("checks require Python assertions")
    ops, _, _ = workload(args.batch_only)
    groups = read(args.csv, args.late, args.batch_only)
    if args.pairs:
        print("case series round order pair1% pair2% round%")
    else:
        print("| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | "
              "A repeat % | B repeat % | Result |")
        print("| --- |" + " ---: |" * 8 + " --- |")
    for op in ops:
        for label in ("null", "text"):
            case = f"{op}-{label}"
            results = [summarize(case, n, groups[case, n], args.pairs) for n in (1, 2)]
            first, second = results
            verdict = first[0] if first[0] == second[0] != "?" else "unresolved"
            if not args.pairs:
                for _, cells in results:
                    print("| " + " | ".join([*cells, verdict]) + " |")


if __name__ == "__main__":
    main()

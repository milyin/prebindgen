"""Validate all recorded batches and reproduce the predeclared paired analysis."""
import argparse
import csv
from math import ceil, comb, expm1, log
from pathlib import Path
from statistics import median

from run import BATCHES, CASES, HEADER, HERE, ROUNDS, schedule, totals


def read(path):
    groups = {case: [] for case in CASES}
    with path.open(newline="") as stream:
        rows = csv.reader(stream)
        if next(rows) != HEADER:
            raise ValueError("unexpected CSV header")
        for r, pos, build in schedule():
            for i, case in enumerate(CASES):
                row = next(rows)
                count, sink = totals(i)
                expected = list(map(str, (r, pos, build, case, count, sink)))
                if len(row) != len(HEADER) or row[:6] != expected:
                    raise ValueError(f"expected {expected}, found {row}")
                ns = list(map(int, row[6:-1]))
                score = median(ns) / count
                if min(ns) <= 0 or score != float(row[-1]):
                    raise ValueError(f"bad timing or median in {row}")
                if pos == 1:
                    groups[case].append({"A": [], "B": []})
                groups[case][-1][build].append(score)
        if next(rows, None) is not None:
            raise ValueError("extra rows")
    return groups


def pct(x):
    return f"{100 * expm1(x):+.3f}"


def summarize(case, rounds, verbose):
    # Both builds' first observations are in pair one, their second in pair two.
    orders = {"AB": [], "BA": []}
    scores = []
    for r, values in enumerate(rounds, 1):
        first, second = [log(b / a) for a, b in zip(values["A"], values["B"])]
        ab, ba = (first, second) if r % 2 else (second, first)
        orders["AB"].append(ab)
        orders["BA"].append(ba)
        scores.append((ab + ba) / 2)
        if verbose:
            print(case, r, *map(pct, (ab, ba, scores[-1])))

    n = len(scores)
    k = max(rank for rank in range(1, n // 2 + 1)
            if 2 * sum(comb(n, i) for i in range(rank)) / 2**n <= 0.05 / len(CASES))
    lo, hi = sorted(scores)[k - 1], sorted(scores)[-k]
    medians, noise = [], []
    for build in ("A", "B"):
        times = [t for values in rounds for t in values[build]]
        medians.append(f"{median(times):.3f}")
        repeats = [abs(log(b / a)) for a, b in zip(times[::2], times[1::2])]
        noise.append(sorted(repeats)[ceil(0.9 * n) - 1])
    ab, ba = map(median, orders.values())
    result = "inconclusive"
    if lo > max(noise) and min(ab, ba) > 0:
        result = "slower"
    if hi < -max(noise) and max(ab, ba) < 0:
        result = "faster"
    cells = [case, *medians, f"{pct(median(scores))} [{pct(lo)}, {pct(hi)}]",
             pct(ab), pct(ba), *map(pct, noise), result]
    return "| " + " | ".join(cells) + " |"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv", type=Path, nargs="?", default=HERE / "samples.csv")
    parser.add_argument("--rounds", action="store_true")
    args = parser.parse_args()
    groups = read(args.csv)
    if args.rounds:
        print("case round AB% BA% combined%")
    summary = [summarize(case, rounds, args.rounds) for case, rounds in groups.items()]
    print(f"Validated {ROUNDS * 4} JVMs and {ROUNDS * 4 * len(CASES) * BATCHES} batches")
    print("| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |")
    print("| --- |" + " ---: |" * 7 + " --- |")
    print(*summary, sep="\n")

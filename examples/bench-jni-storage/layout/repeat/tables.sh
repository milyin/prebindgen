#!/usr/bin/env bash
# Keep the full mixed input for validation. Display only the two planned cases.
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
cat <<'TEXT'
# Replacing 16 rows across the layout change

[Procedure and conclusions](README.md) · [Repeat totals](direct.csv) · [Earlier totals](../direct.csv)

Times are ns per public call. A precedes the change and B has the shared
layout. Positive paired changes mean B took longer. AB and BA split
adjacent pairs by launch order. Repeat columns give the median (maximum)
absolute percent change between launches of the same build in a round.

TEXT
for batches in 1–9 3–9; do
    flags=()
    if [[ $batches == 3–9 ]]; then flags=(--late); fi
    echo "## Batches $batches"
    for run in Repeat Earlier; do
        file=direct.csv
        if [[ $run == Earlier ]]; then file=../direct.csv; fi
        echo
        echo "### $run · $batches"
        echo
        python3 ../../summarize.py "${flags[@]}" "$file" | awk 'NR <= 2 || /^\| slice-/'
    done
    echo
done

cat <<'TEXT'
## Interval endpoints before display rounding

Slower rounds have a positive mean log ratio. Ranks 4 and 13 are
percent changes, shown at full floating-point precision.

| Run | Batches | Case | Series | Slower rounds | Rank 4 | Rank 13 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
TEXT
PYTHONPATH=../.. python3 - <<'PYTHON'
from math import expm1, log
from pathlib import Path
from summarize import read

for run, path in (("Repeat", "direct.csv"), ("Earlier", "../direct.csv")):
    for batches, late in (("1–9", False), ("3–9", True)):
        groups = read(Path(path), late)
        for case in ("slice-null", "slice-text"):
            for series in (1, 2):
                scores = []
                for launches in groups[case, series].values():
                    first, second = dict(launches[:2]), dict(launches[2:])
                    scores.append((log(first["B"] / first["A"]) + log(second["B"] / second["A"])) / 2)
                scores.sort()
                slower = sum(x > 0 for x in scores)
                lo, hi = (100 * expm1(scores[i]) for i in (3, 12))
                print(f"| {run} | {batches} | {case} | {series} | {slower}/16 | {lo} | {hi} |")
PYTHON

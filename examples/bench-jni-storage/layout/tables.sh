#!/usr/bin/env bash
# Replay the saved samples with the project's estimators.
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
cat <<'TEXT'
# JNI storage with the shared C layout

[Methods, interpretation and hashes](README.md)

Times are ns per public call. Positive changes mean the integrated build
took longer. Brackets give the sign interval. The two order columns split
changes by launch order. Repeat columns show the median (maximum) absolute
percent change for two launches of the same build within a round.

TEXT
for pair in baseline direct; do
    if [[ $pair == baseline ]]; then control=0.5.1; else control="develop before repr(C)"; fi
    echo "## Shared layout vs $control"
    echo
    echo "[Raw batches and launch order]($pair.csv) · A is $control and B is integrated."
    echo
    python3 ../summarize.py "$pair.csv"
    echo
    echo "### Batches 3–9 against $control"
    echo
    python3 ../summarize.py --late "$pair.csv"
    echo
done
# Show the rank that rounds to +0.00% in the direct comparison.
echo '### Null slice lower bounds against develop before repr(C)'
echo
PYTHONPATH=.. python3 - <<'PYTHON'
from math import sqrt
from pathlib import Path
from summarize import read

print("| Batches | Series | Slower rounds | Rank 4 change % |")
print("| --- | ---: | ---: | ---: |")
for late in (False, True):
    groups = read(Path("direct.csv"), late)
    for series in (1, 2):
        changes = []
        for launches in groups["slice-null", series].values():
            # Geometric mean of the two ratios, independent of launch order.
            a, b = ([v for side, v in launches if side == key] for key in "AB")
            changes.append(100 * (sqrt(b[0] * b[1] / (a[0] * a[1])) - 1))
        slower = sum(x > 0 for x in changes)
        batches = "3–9" if late else "1–9"
        print(f"| {batches} | {series} | {slower}/16 | {sorted(changes)[3]:+.6f} |")
PYTHON

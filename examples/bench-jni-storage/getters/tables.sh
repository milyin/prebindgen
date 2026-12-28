#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Mixed JNI storage calls

[Findings and methods](README.md) · [0.5.1 data](release.csv) · [Preceding develop data](direct.csv)

B is the merged build. A is the indicated control. Times are ns per public
call. Positive changes mean B took longer. Brackets give paired intervals.
AB and BA split changes by launch order. Repeat columns show the median
(maximum) absolute percentage change within a round for the same build.
Each result uses both series for that window.
TEXT
for control in release direct; do
    title=0.5.1
    if [[ $control == direct ]]; then title="preceding develop"; fi
    for batches in 1–9 3–9; do
        flags=()
        if [[ $batches == 3–9 ]]; then flags=(--late); fi
        printf '\n## Against %s · batches %s\n\n' "$title" "$batches"
        python3 -B ../summarize.py "${flags[@]}" "$control.csv"
    done
done

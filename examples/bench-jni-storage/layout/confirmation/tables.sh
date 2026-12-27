#!/usr/bin/env bash
# Validate the full mixed runs before selecting the three cases and control.
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Three 16-row operations and the unlabelled put control

[Interpretation and methods](README.md) · [Fresh totals](direct.csv) · [Repeat totals](../repeat/direct.csv) · [First totals](../direct.csv)

A precedes the layout change. B uses the shared layout. Times are ns per
public call. Positive changes mean B took longer. Brackets give the paired
interval. AB and BA split pairs by launch order. Repeat columns show the
median (maximum) absolute percent change between the two launches of a
build in each round. Each result uses both series of that comparison.
TEXT

for batches in 1–9 3–9; do
    flags=()
    if [[ $batches == 3–9 ]]; then flags=(--late); fi
    echo
    echo "## Batches $batches"
    for run in Fresh Repeat First; do
        case $run in
            Fresh) file=direct.csv ;;
            Repeat) file=../repeat/direct.csv ;;
            First) file=../direct.csv ;;
        esac
        echo
        echo "### $run · $batches"
        echo
        python3 -B ../../summarize.py "${flags[@]}" "$file" |
            awk 'NR == 1 {sub(/ Run /, " Series ")} NR <= 2 || /^\| (slice-text|vector-text|batch-null|slice-null) /'
    done
done

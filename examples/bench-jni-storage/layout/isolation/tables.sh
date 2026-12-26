#!/usr/bin/env bash
# Replay the saved confirmation and all four comparisons independently.
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Shared layout change by workload

[Methods and findings](README.md) · [Saved confirmation](../confirmation/direct.csv) · [Mixed](mixed.csv) · [Slice](slice.csv) · [Vector](vector.csv) · [Batch](batch.csv)

A precedes the layout change. B uses the shared layout. Times are ns per
public call. Positive changes mean B took longer. Brackets give the paired
interval. AB and BA split pairs by launch order. Repeat columns show the
median (maximum) absolute percent change between the two launches of a
build in each round. Each result uses both series of that comparison.
TEXT

for batches in 1–9 3–9; do
    window=()
    if [[ $batches == 3–9 ]]; then window=(--late); fi
    echo
    echo "## Batches $batches"
    for mode in confirmation mixed slice vector batch; do
        file=$mode.csv
        flags=()
        case $mode in
            confirmation) file=../confirmation/direct.csv ;;
            mixed) ;;
            *) flags=("--$mode-only") ;;
        esac
        echo
        echo "### ${mode^} · $batches"
        echo
        python3 -B ../../summarize.py "${window[@]}" "${flags[@]}" "$file" |
            sed '1s/ Run / Series /'
    done
done

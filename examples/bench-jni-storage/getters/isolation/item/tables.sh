#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Retained Kotlin item delivery after the getter change

[Findings and methods](README.md) · [Previous mixed run](../tables.md)

A is the control named in each heading. B is the getter merge. Times are ns
per call. A positive change means B took longer. Brackets give paired
intervals. AB and BA split the adjacent pairs by launch order. Repeat
columns show the median (maximum) absolute percentage change between the
same build's two launches in each round. Each decision uses both series
in that window.
TEXT
runs=(direct-mixed direct-item release-mixed release-item initial-direct-mixed second-direct-mixed)
for file in "${runs[@]}"; do
    control="preceding develop"
    if [[ $file == *release-* ]]; then control=0.5.1; fi
    mode=Mixed
    flags=()
    if [[ $file == *-item ]]; then
        mode="Item only"
        flags=(--item-only)
    fi
    case $file in
        initial-*) mode="First contended mixed run" ;;
        second-*) mode="Second contended mixed run" ;;
    esac
    printf '\n## %s against %s\n\n[Raw batches](%s.csv) · [Host samples](%s-load.csv)\n' \
        "$mode" "$control" "$file" "$file"
    for batches in 1–9 3–9; do
        if [[ $batches == 3–9 ]]; then flags+=(--late); fi
        printf '\n### %s against %s · batches %s\n\n' "$mode" "$control" "$batches"
        python3 -B ../../../summarize.py "${flags[@]}" "$@" "$file.csv"
    done
done
python3 -B ../host.py "${runs[@]}"

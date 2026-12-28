#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Mixed storage calls by getter hint

[Findings and methods](README.md) · [Linked code](entries.txt) · [Host activity](#host-activity)

A and B in each table mean the first and second builds in its heading.
Positive changes mean B took longer. Times are ns per call. Brackets give
paired intervals. AB and BA split the pairs by launch order. Repeat columns
give median (maximum) absolute change in percent between the two launches
of the same build in a round. Each decision uses both series in that window.
TEXT
runs=(SD VD BD BS BV AD)
# Retain each complete attempt that overlapped compilation separately.
for file in ??-[0-9]*-load.csv; do
    if [[ -f $file ]]; then runs+=("${file%-load.csv}"); fi
done
for pair in "${runs[@]}"; do
    case ${pair%-*} in
        SD) title="Single only to both" ;;
        VD) title="Vector only to both" ;;
        BD) title="Neither to both" ;;
        BS) title="Neither to single only" ;;
        BV) title="Neither to vector only" ;;
        AD) title="0.5.1 to unchanged develop" ;;
    esac
    if [[ $pair == *-* ]]; then title="$title (contended attempt ${pair#*-})"; fi
    printf '\n## %s\n\n[Raw batches](%s.csv) · [Host samples](%s-load.csv)\n' "$title" "$pair" "$pair"
    flags=()
    for batches in 1–9 3–9; do
        if [[ $batches == 3–9 ]]; then flags+=(--late); fi
        printf '\n### %s · batches %s\n\n' "$title" "$batches"
        python3 -B ../../../summarize.py "${flags[@]}" "$@" "$pair.csv"
    done
done
python3 -B ../host.py "${runs[@]}" AD-partial

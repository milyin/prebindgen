#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# JNI storage after the getter change

[Findings and methods](README.md) · [Earlier mixed comparison](../tables.md)

A is the indicated control. B is the getter merge. Times are ns per public
call. Positive changes mean B took longer. Brackets give paired intervals.
AB and BA split changes by launch order. Repeat columns show the median
(maximum) absolute percentage change between the same build's two launches
per round. Each decision uses both series for that window.
TEXT
for file in mixed direct-vector direct-take release-vector release-take initial initial-vector initial-take; do
    control="preceding develop"
    if [[ $file == release-* ]]; then control=0.5.1; fi
    mode=${file##*-}
    flags=()
    case $mode in
        initial) mode=mixed ;;
        mixed) ;;
        *) flags=("--$mode-only") ;;
    esac
    if [[ $file == initial* ]]; then mode="Initial $mode run with competing builds"; fi
    printf '\n## %s against %s\n\n[Raw batches](%s.csv) · [Host samples](%s-load.csv)\n' \
        "${mode^}" "$control" "$file" "$file"
    for batches in 1–9 3–9; do
        if [[ $batches == 3–9 ]]; then flags+=(--late); fi
        printf '\n### %s against %s · batches %s\n\n' "${mode^}" "$control" "$batches"
        python3 -B ../../summarize.py "${flags[@]}" "$@" "$file.csv"
    done
done

python3 -B host.py initial mixed initial-vector initial-take \
    direct-vector direct-take release-vector release-take

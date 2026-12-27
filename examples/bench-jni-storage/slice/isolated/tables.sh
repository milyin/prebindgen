#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# JNI storage comparisons

[Methods and findings](README.md). Times are ns per public call. Changes
are paired percentages for B relative to A. Positive values mean slower.
Brackets show ranks 4 and 13 of 16 round scores. AB and BA split the pairs
by order. Repeat columns show the median (maximum) absolute percentage
change within each build in a round. Both series determine each result.
TEXT
for pair in control release direct; do
    case $pair in
        control) title='0.5.1 to develop' ;;
        release) title='0.5.1 to candidate' ;;
        direct) title='Develop to candidate' ;;
    esac
    echo
    echo "## $title"
    for mode in slice mixed; do
        file=$pair-$mode.csv
        flags=()
        if [[ $mode == slice ]]; then flags=(--slice-only); fi
        for batches in 1–9 3–9; do
            if [[ $batches == 3–9 ]]; then flags+=(--late); fi
            echo
            echo "### [$title, $mode]($file) · batches $batches"
            echo
            python3 -B ../../summarize.py "${flags[@]}" "$file"
        done
    done
done

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cat <<'TEXT'
# Batch callback timing

[Method and interpretation](README.md) · [Artifact hashes](sha256.txt)

A is pre-fix develop and B is integrated. Times are ns per public call.
Positive changes mean B took longer. Brackets give the paired sign
interval. AB and BA split the estimates by launch order. Repeat columns
show the median (maximum) absolute percentage change between launches
of the same build within a round.

TEXT
for run in mixed batch pack decode total; do
    flags=()
    if [[ $run != mixed ]]; then flags=(--batch-only); fi
    case $run in
        mixed) echo '## Mixed workload' ;;
        batch) echo '## Callback only' ;;
        pack) echo '## Diagnostic · native packing'
              echo
              echo 'The three diagnostic tables share [instrumented builds](diagnostic-sha256.txt) and JVMs.' ;;
        decode) echo '## Diagnostic · Kotlin decoding' ;;
        total) echo '## Diagnostic · whole call including instrumentation' ;;
    esac
    echo
    echo "[Raw samples and launch order]($run.csv)"
    echo
    python3 -B ../summarize.py "${flags[@]}" "$run.csv"
    echo
    echo '### Batches 3–9'
    echo
    python3 -B ../summarize.py "${flags[@]}" --late "$run.csv"
    if [[ $run != total ]]; then echo; fi
done

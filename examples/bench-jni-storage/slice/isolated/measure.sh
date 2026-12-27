#!/usr/bin/env bash
# The comparison directories link to the same three builds for both modes.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../..")
out=$(realpath "$1")
compare() (
    cd "$1"
    taskset -c 2 bash "$bench/layout/isolation/load.sh" >load.csv &
    monitor=$!
    trap 'kill "$monitor"' EXIT
    python3 -B "$bench/measure.py" --slice-only .
    python3 -B "$bench/measure.py" .
)
(cd "$out" && sha256sum -c sha256.txt)
if [[ ${2:-} != --candidate-only ]]; then compare "$out"; fi
compare "$out/release"
compare "$out/direct"
(cd "$out" && sha256sum -c sha256.txt)
taskset -c 4 python3 -B examples/bench-callbacks/compare.py \
    --variant "main=$out/A/scalar" --variant "develop=$out/B/scalar" \
    --variant "candidate=$out/D/scalar" --jvms 6 --iterations 80000 \
    --directions --output "$out/directions"
# Preserve integer batch totals in addition to compare.py's ns/call results.
(
    cd "$out/directions"
    echo 'round,position,build,case,calls,total_ns'
    builds=(main develop candidate)
    for round in {0..5}; do
        for position in {0..2}; do
            build=${builds[(round + position) % 3]}
            sed -n "s/^BENCH,/$((round+1)),$((position+1)),$build,/p" "run-$round-$build.log"
        done
    done
) > "$out/owned.csv"

#!/usr/bin/env bash
# Run after prepare.sh, with CPU 4 and its sibling CPU 0 free.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/..")
cd "$1"
compare() (
    cd "$1"
    taskset -c 2 bash "$bench/layout/isolation/load.sh" > load.csv &
    monitor=$!
    trap 'kill "$monitor"' EXIT
    python3 -B "$bench/measure.py" .
)
sha256sum -c sha256.txt
for pair in release direct; do
    compare "$pair"
    sha256sum -c sha256.txt
done

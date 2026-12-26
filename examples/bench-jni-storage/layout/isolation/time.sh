#!/usr/bin/env bash
# Run after layout/run.sh --prepare-isolation, with no competing builds.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../..")
cd "$1"
sha256sum -c sha256.txt
for mode in mixed slice vector batch; do
    flags=()
    if [[ $mode != mixed ]]; then flags=("--$mode-only"); fi
    echo "$mode"
    python3 -B "$bench/measure.py" "${flags[@]}" direct
    sha256sum -c sha256.txt
done

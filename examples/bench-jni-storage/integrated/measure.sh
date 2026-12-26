#!/usr/bin/env bash
# Run only after all three builds and smoke checks have completed.
set -euo pipefail
out=$(realpath "$1")
bench=examples/bench-jni-storage
for pair in baseline direct; do
    python3 "$bench/measure.py" "$out/$pair"
done
python3 "$bench/take/controls.py" --matched "$out"
for suite in directions calls; do
    taskset -c 0,1,2,3 python3 examples/bench-callbacks/compare.py \
        --variant "main=$out/A/scalar" --variant "develop=$out/B/scalar" \
        --variant "integrated=$out/D/scalar" --jvms 6 --iterations 80000 \
        "--$suite" --output "$out/$suite"
done
python3 "$bench/take/shared.py" "$out"

#!/usr/bin/env bash
# Run from the repository root, after prepare.sh.
set -euo pipefail
out=$(realpath "$1")
bench=$(realpath examples/bench-jni-storage)
source "$bench/getters/isolation/compare.sh"

wait_idle() {
    python3 -B - <<'PY'
from pathlib import Path
import time

def sample():
    rows = (line.split() for line in Path("/proc/stat").read_text().splitlines())
    return {r[0]: (int(r[4]), sum(map(int, r[1:9]))) for r in rows if r[0] in ("cpu", "cpu0", "cpu4")}

while True:
    before = sample()
    time.sleep(15)
    after = sample()
    assert len(before) == 3
    if all(after[c][0] - idle >= .8 * (after[c][1] - ticks) for c, (idle, ticks) in before.items()):
        break
PY
}

cd "$out"
sha256sum -c sha256.txt
for base in B A; do
    for mode in slice mixed; do
        name="$base-$mode"
        test ! -e "$name" || continue
        mkdir "$name"
        ln -s "../$base" "$name/A"
        ln -s ../D "$name/B"
        wait_idle
        compare "$name" "$mode"
        sha256sum -c sha256.txt
    done
done

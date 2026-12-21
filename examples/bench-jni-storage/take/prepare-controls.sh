#!/usr/bin/env bash
# Run after compile.sh on A (0.5.1), B (develop) and D (candidate).
set -euo pipefail
out=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
for side in A B D; do
    dest="$out/$side"
    mkdir -p "$dest/scalar/fixture"
    lock="$here/${side/D/B}.scalar.lock.snapshot"
    cp "$lock" "$dest/scalar/fixture/Cargo.lock"
    PYTHONPATH=examples/bench-callbacks python3 - "$dest" <<'PY'
from pathlib import Path
import sys
from prepare import prepare
root = Path(sys.argv[1])
prepare(root, root / "scalar", Path("examples/bench-callbacks"), "CallbackBench.kt")
PY
    cmp "$lock" "$dest/scalar/fixture/Cargo.lock"
    grep '^import ' "$dest/Bench.kt" > "$dest/Controls.kt"
    cat "$here/Controls.kt" >> "$dest/Controls.kt"
    "${KOTLINC:-kotlinc}" -cp "$dest/bench.jar:$dest/scalar/bench.jar" \
        "$dest/Controls.kt" -d "$dest/controls.jar"
done

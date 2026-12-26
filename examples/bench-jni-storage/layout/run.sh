#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
set -euo pipefail
export CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
unset CARGO_TARGET_DIR
here=$(realpath "$(dirname "$0")")
bench=$(dirname "$here")
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"

sides=(A B D)
pairs=(baseline direct)
if [[ ${2:-} == --direct-only || ${2:-} == --prepare-isolation ]]; then
    sides=(B D)
    pairs=(direct)
fi
for side in "${sides[@]}"; do
    case $side in
        A) rev=5e149f869710dfb71162c5af854c20e3ccb44cef ;;
        B) rev=ce7083398beb91c7e33dbef0dad175551206bb24 ;;
        D) rev=7e4f562ffddeed5187ff8264a66b03ace9e9d938 ;;
    esac
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
    )
done

# Both develop callers use B's imports. In direct/ the CSV calls them A and B.
mkdir "$out/direct"
ln -s ../B "$out/direct/A"
ln -s ../D "$out/direct/B"
sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/compile-develop.sh"
if [[ ${2:-} == --prepare-isolation ]]; then
    # Compile all four entry points into each jar before any measurements.
    sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
         /"time" -> timeCalls()/a\    "slice" -> timeSlices()\n    "vector" -> timeVectors()\n    "batch" -> timeBatches()
         s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
    cat "$bench/isolation/Batch.kt" "$here/isolation/Isolated.kt" >> "$out/Bench.kt"
else
    cp "$bench/Bench.kt" "$out/"
fi
if [[ ${sides[0]} == B ]]; then
    bash "$out/compile-develop.sh" "$out"
else
    bash "$bench/compile.sh" "$out"
    mkdir "$out/baseline"
    ln -s ../A "$out/baseline/A"
    ln -s ../D "$out/baseline/B"
fi
bash "$out/compile-develop.sh" "$out/direct"

bash "$here/check.sh" "$out" "${sides[@]}"
PYTHONPATH="$bench" python3 - "$out" "${sides[@]}" <<'PYTHON'
from measure import launch
from pathlib import Path
import sys
for side in sys.argv[2:]:
    assert launch(Path(sys.argv[1]) / side, "check") == ["OK"]
    print(side, "checked JNI passed")
PYTHON
(
    cd "$out"
    for side in "${sides[@]}"; do
        sha256sum "$side"/{bench.jar,target/release/libperftest_kotlin.so,recovery.jar}
    done > sha256.txt
    sha256sum D/smoke.jar >> sha256.txt
)
if [[ ${2:-} == --prepare-isolation ]]; then
    diff -u "$here/confirmation/layout.csv" "$out/layout.csv"
    exit 0
fi
for pair in "${pairs[@]}"; do
    python3 "$bench/measure.py" "$out/$pair"
done
(cd "$out" && sha256sum -c sha256.txt)

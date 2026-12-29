#!/usr/bin/env bash
# Run from the repository root with this study's candidate tree available.
set -euo pipefail
bench=$(realpath examples/bench-jni-storage)
here=$(realpath examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline)
out=$(realpath "$1")
mkdir "$out" "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp" CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
python3 -B - "$here" "$out" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
from builds import BASE, candidate, measure, run
out=Path(sys.argv[2])
(out/"develop.lock").write_text(measure.lockfile())
(out/"pins").write_text(f"A {run.LEGACY}\nB {BASE}\nD {candidate(out)}\n")
PY
while read -r side rev; do
    mkdir "$out/work"
    git archive "$rev" | tar -xf - -C "$out/work"
    (
        cd "$out/work"
        lock="$out/develop.lock"
        if [[ $side == A ]]; then lock="$bench/A.lock.snapshot"; fi
        cp "$lock" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$lock" Cargo.lock
    )
    mv "$out/work" "$out/$side"
done < "$out/pins"

# Use the slice-isolation jar for both modes and share it across modern links.
cp "$bench/compile.sh" "$out/"
sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
     /"time" -> timeCalls()/a\    "slice" -> timeSlices()\n    "vector" -> timeVectors()\n    "batch" -> timeBatches()
     s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
cat "$bench/isolation/Batch.kt" "$bench/layout/isolation/Isolated.kt" >> "$out/Bench.kt"
bash "$out/compile.sh" "$out"
cp "$out/B/"{bench.jar,Bench.kt} "$out/D/"
bash "$bench/layout/check.sh" "$out"
cd "$out"
for side in A B D; do
    (
        cd "$side"
        sed '/^private fun NativeHandle.closed()/q' Bench.kt > Snapshots.kt
        cat "$bench/getters/Snapshots.kt" >> Snapshots.kt
        "${KOTLINC:-kotlinc}" -cp bench.jar Snapshots.kt -d snapshots.jar
        java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
            -cp bench.jar:snapshots.jar SnapshotsKt 2>&1 | tee snapshots.log
        diff -u <(echo 'SNAPSHOTS OK') snapshots.log
    )
done
sha256sum {A,B,D}/{Cargo.lock,bench.jar,target/release/libperftest_kotlin.so,recovery.jar,snapshots.jar} \
    {B,D}/examples/perftest-flat/src/labelled_storage.rs D/smoke.jar > sha256.txt

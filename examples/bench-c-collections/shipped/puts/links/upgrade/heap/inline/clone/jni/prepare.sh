#!/usr/bin/env bash
# From the repository root, use a fresh output directory for the three builds.
set -euo pipefail
bench=$(realpath examples/bench-jni-storage)
here=$(realpath examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/clone)
out=$(realpath "$1")
mkdir "$out" "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp" CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
python3 -B - "$here" "$out" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
from build_clone import BASE, candidate, lockfile, run
out=Path(sys.argv[2])
(out/"develop.lock").write_text(lockfile())
(out/"pins").write_text(f"A {run.LEGACY}\nB {BASE}\nD {candidate(out)}\n")
PY
cmp "$here/jni/pins" "$out/pins"
while read -r side rev; do
    mkdir "$out/work"
    git archive "$rev" | tar -xf - -C "$out/work"
    (
        cd "$out/work"
        lock="$out/develop.lock"
        if [[ $side == A ]]; then lock="$bench/A.lock.snapshot"; fi
        cp "$lock" Cargo.lock
        cargo tree --locked --offline -p perftest-kotlin | sed "s|$out/work|WORK|g" > dependencies.txt
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$lock" Cargo.lock
    )
    mv "$out/work" "$out/$side"
done < "$out/pins"
cmp "$out/"{B,D}/dependencies.txt

# Use the slice-isolation jar for both modes and share it across modern links.
cp "$bench/compile.sh" "$out/"
sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
     /"time" -> timeCalls()/a\    "slice" -> timeSlices()\n    "vector" -> timeVectors()\n    "batch" -> timeBatches()
     s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
cat "$bench/isolation/Batch.kt" "$bench/layout/isolation/Isolated.kt" >> "$out/Bench.kt"
bash "$out/compile.sh" "$out"
cp "$out/B/"{bench.jar,Bench.kt} "$out/D/"
bash "$bench/layout/check.sh" "$out"
cmp "$here/../jni/layout.csv" "$out/layout.csv"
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

# Same take/read extraction as the slot recovery study, compiled once per API.
for side in A B; do
    (
        cd "$side"
        sed -n '/^import /p' Bench.kt > Writes.kt
        sed -e 's/bench.ownedNew(42L, ::fail).use { owner ->/run {/' -e '/check(bench\./d' \
            "$bench/take/Controls.kt" >> Writes.kt
        sed '/^private fun NativeHandle.closed()/q' Bench.kt > Reuse.kt
        cat "$here/jni/Reuse.kt" >> Reuse.kt
        "${KOTLINC:-kotlinc}" -cp bench.jar Writes.kt Reuse.kt -d writes.jar
    )
done
cp B/{writes.jar,Writes.kt,Reuse.kt} D/
for side in A B D; do
    (
        cd "$side"
        java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
            -cp bench.jar:writes.jar ReuseKt 2>&1 | tee reuse.log
        diff -u <(echo 'REUSE OK') reuse.log
    )
done
sha256sum {A,B,D}/{Cargo.lock,dependencies.txt,bench.jar,writes.jar,\
target/release/libperftest_kotlin.so,recovery.jar,snapshots.jar,Bench.kt,Writes.kt,Reuse.kt} \
    {B,D}/examples/perftest-flat/src/labelled_storage.rs D/smoke.jar > sha256.txt

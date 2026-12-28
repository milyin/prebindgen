#!/usr/bin/env bash
# Run from the repository root after prepare.sh.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../../..")
out=$(realpath "$1")
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"

# Compile the original mixed caller once per API. Check the generated trees
# and loader before sharing the develop jar and its source with all variants.
project=examples/perftest-kotlin
for side in B S V D; do
    diff -qr "$out/D/$project/generated" "$out/$side"/target/release/build/perftest-kotlin-*/out
    cmp "$out/B/$project/kotlin/io/prebindgen/perftest/NativeLibrary.kt" \
        "$out/$side/$project/kotlin/io/prebindgen/perftest/NativeLibrary.kt"
done
bash "$bench/compile.sh" "$out"
grep '[AB]/bench.jar' "$bench/getters/sha256.txt" | (cd "$out" && sha256sum -c -)
for side in S V D; do
    cp "$out/B/"{bench.jar,Bench.kt} "$out/$side/"
done
bash "$bench/layout/check.sh" "$out" A B D S V
cd "$out"
for side in A B D S V; do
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
sha256sum {A,B,D,S,V}/{Cargo.lock,bench.jar,target/release/libperftest_kotlin.so,recovery.jar,snapshots.jar} \
    {B,D,S,V}/examples/perftest-flat/src/labelled_storage.rs D/smoke.jar > sha256.txt

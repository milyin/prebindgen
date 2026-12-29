#!/usr/bin/env bash
# Compile one set of modern callers, then run each against every library.
set -euo pipefail
out=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
bench=$(realpath examples/bench-jni-storage)
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
cd "$out"
# Use the modern arm of compile.sh and the previous study's exact workloads.
sed 's/for side in A B; do/for side in B; do/' "$bench/compile.sh" > compile.sh
sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
     /"time" -> timeCalls()/a\    "slice" -> timeSlices()\n    "vector" -> timeVectors()\n    "batch" -> timeBatches()
     s/expected check or time/unknown workload/' "$bench/Bench.kt" > Bench.kt
cat "$bench/isolation/Batch.kt" "$bench/layout/isolation/Isolated.kt" >> Bench.kt
bash compile.sh "$out"
(
    cd B
    sed -n '/^import /p' Bench.kt > Writes.kt
    sed -e 's/bench.ownedNew(42L, ::fail).use { owner ->/run {/' -e '/check(bench\./d' \
        "$bench/take/Controls.kt" >> Writes.kt
    for src in "$here/../jni/Reuse.kt" "$bench/layout/Recovery.kt" "$bench/getters/Snapshots.kt"; do
        sed '/^private fun NativeHandle.closed()/q' Bench.kt > "${src##*/}"
        cat "$src" >> "${src##*/}"
    done
    "${KOTLINC:-kotlinc}" -cp bench.jar Writes.kt Reuse.kt -d writes.jar
    "${KOTLINC:-kotlinc}" -cp bench.jar Snapshots.kt Recovery.kt -d checks.jar
)
grep -E '  B/(Bench.kt|Writes.kt|Reuse.kt|Cargo.lock|dependencies.txt)$' "$here/../jni/sha256.txt" | sha256sum -c -
bash "$bench/integrated/check.sh" "$out"
for side in A D; do cp B/{bench,writes,checks}.jar "$side/"; done
for side in A B; do cp D/smoke.jar "$side/"; done

echo 'build,size,alignment,id,seq,value,flag,label' > layout.csv
for side in A B D; do
    (
        cd "$side"
        for lib in target/release/deps/libperftest_flat-*.rlib; do
            rustc --edition 2021 -O -L dependency=target/release/deps \
                --extern "perftest_flat=$lib" "$bench/layout/layout.rs" -o layout
            ./layout
        done > offsets
        test "$(sort -u offsets | wc -l)" = 1
        echo "$side,$(head -1 offsets)" >> ../layout.csv

        jvm=(java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release)
        for test in Recovery Snapshots Reuse; do
            "${jvm[@]}" -cp bench.jar:checks.jar:writes.jar "${test}Kt" 2>&1 | tee "$test.log"
            grep -Fxq "${test^^} OK" "$test.log"
        done
        if [[ $side != D ]]; then
            "${jvm[@]}" -jar smoke.jar 2>&1 | tee smoke.log
        fi
        grep -Fxq 'STORAGE OK' smoke.log
        for id in 0 1; do
            for log in Recovery.log smoke.log; do grep -Fq "expected labelled failure $id" "$log"; done
        done
        if grep -i warning {Recovery,Snapshots,Reuse,smoke}.log; then exit 1; fi
    )
done
cmp "$here/../jni/layout.csv" layout.csv
sha256sum {A,B,D}/{Cargo.lock,dependencies.txt,bench.jar,writes.jar,checks.jar,smoke.jar,\
target/release/libperftest_{kotlin,c}.so,examples/perftest-flat/src/labelled_storage.rs,\
examples/perftest-kotlin/generated/bindings.rs,examples/perftest-c/generated/labelled.{h,rs}} \
    B/{Bench,Writes,Reuse,Recovery,Snapshots}.kt D/Smoke.kt pins layout.csv > sha256.txt

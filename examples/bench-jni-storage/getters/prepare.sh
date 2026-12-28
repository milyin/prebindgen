#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
bench=$(dirname "$here")
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
export CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR

# Both develop workspaces added one local dependency to the historical lock.
sed '/^name = "example-cbindgen"$/,/^]$/ {
    /^ "prebindgen-c",$/a\ "prebindgen-declarations",
}' "$bench/B.lock.snapshot" > "$out/develop.lock"

for side in A B D; do
    lock="$out/develop.lock"
    case $side in
        A) rev=5e149f869710dfb71162c5af854c20e3ccb44cef
           lock="$bench/A.lock.snapshot" ;;
        B) rev=143900b0892b094a8ea0fa462e06de15a88e7827 ;;
        D) rev=fbcadc373d4d01418d48952cf1cc1fa86deec83f ;;
    esac
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$lock" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$lock" Cargo.lock
    )
done

# Use the stock compiler driver with develop imports for both B and D.
for pair in release direct; do
    mkdir "$out/$pair"
    side=A
    if [[ $pair == direct ]]; then side=B; fi
    ln -s "../$side" "$out/$pair/A"
    ln -s ../D "$out/$pair/B"
done
# Each build uses one jar across all requested workloads. The compiler
# reads Bench.kt next to its driver, including for the D-only invocation.
cp "$bench/compile.sh" "$out/"
if [[ ${2:-} == --isolation ]]; then
    sed '/"time" -> timeCalls()/a\    "vector" -> timeVectors()\n    "take" -> timeTakes()
         s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
    cat "$bench/layout/isolation/Isolated.kt" "$here/isolation/Take.kt" >> "$out/Bench.kt"
elif [[ ${2:-} == --item ]]; then
    sed '/"time" -> timeCalls()/a\    "item" -> timeItems()
         s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
    cat "$here/isolation/item/Item.kt" >> "$out/Bench.kt"
else
    cp "$bench/Bench.kt" "$out/"
fi
bash "$out/compile.sh" "$out"
sed 's/for side in A B/for side in B/' "$out/compile.sh" > "$out/compile-d.sh"
bash "$out/compile-d.sh" "$out/direct"
cmp "$out/"{B,D}/bench.jar

# Includes generated tree comparisons, recovery on each build and D's shipped smoke.
bash "$bench/layout/check.sh" "$out"
cd "$out"
for side in A B D; do
    (
        cd "$side"
        sed '/^private fun NativeHandle.closed()/q' Bench.kt > Snapshots.kt
        cat "$here/Snapshots.kt" >> Snapshots.kt
        "${KOTLINC:-kotlinc}" -cp bench.jar Snapshots.kt -d snapshots.jar
        java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
            -cp bench.jar:snapshots.jar SnapshotsKt > snapshots.log 2>&1 || { cat snapshots.log; exit 1; }
        diff -u <(echo 'SNAPSHOTS OK') snapshots.log
        echo "$side snapshots passed"
    )
    echo "$side" >> symbols.txt
    getter=labelled_storage_get
    if [[ $side == A ]]; then getter=storage_get; fi
    nm -SC "$side/target/release/libperftest_kotlin.so" |
        grep -E " T .*JNINative_(storageGet|call_1labelled_1storage_1get)| t .*::${getter}(_vec)?$" >> symbols.txt
done
cat symbols.txt
sha256sum {A,B,D}/{Cargo.lock,bench.jar,target/release/libperftest_kotlin.so,recovery.jar,snapshots.jar} \
    D/smoke.jar > sha256.txt

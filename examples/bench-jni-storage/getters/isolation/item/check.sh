#!/usr/bin/env bash
# Compare the mixed JVM method against the original caller before timing.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../../..")
out=$(realpath "$1")
cd "$out"
sha256sum -c sha256.txt
cmp B/bench.jar D/bench.jar
diff -u "$bench/getters/layout.csv" layout.csv

mkdir stock stock/{A,B}
for side in A B; do
    for sub in examples target; do
        ln -s "../../$side/$sub" "stock/$side/$sub"
    done
done
bash "$bench/compile.sh" stock
grep '[AB]/bench.jar' "$bench/getters/sha256.txt" | (cd stock && sha256sum -c -)
for side in A B; do
    for dir in "stock/$side" "$side"; do
        # The two lambdas can load "it" from a different constant pool index.
        javap -p -c -classpath "$dir/bench.jar" BenchKt |
            sed -n '/^  private static final void timeCalls[($]/,/^$/p' |
            sed -E '/ldc_w .*\/\/ String it$/s/#[0-9]+/#N/' > "$dir/timeCalls.txt"
        test "$(grep -c '^  private static final void timeCalls' "$dir/timeCalls.txt")" = 3
    done
    diff -u "stock/$side/timeCalls.txt" "$side/timeCalls.txt"
done

for side in A B D; do
    echo "$side"
    if [[ $side == A ]]; then
        names=(payloadHandlerNew storageCallback)
    else
        names=(call_1labelled_1payload_1handler_1new call_1labelled_1storage_1callback)
    fi
    for name in "${names[@]}"; do
        nm -SC "$side/target/release/libperftest_kotlin.so" |
            grep -E " T .*JNINative_${name}(_1[0-9a-f]+)?$"
    done
done > entries.txt
cat entries.txt

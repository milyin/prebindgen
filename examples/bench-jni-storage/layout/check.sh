#!/usr/bin/env bash
set -euo pipefail
out=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
bench=$(dirname "$here")
project=examples/perftest-kotlin
shift
if (( $# == 0 )); then set -- A B D; fi

if [[ $1 == A ]]; then
    # The old generator writes into the source tree. Check against the original archive.
    mkdir "$out/snapshot"
    git archive 5e149f869710dfb71162c5af854c20e3ccb44cef \
        "$project/src/generated_bindings.rs" "$project/kotlin/generated" | tar -x -C "$out/snapshot"
    for src in src/generated_bindings.rs kotlin/generated; do
        diff -qr "$out/snapshot/$project/$src" "$out/A/$project/$src"
    done
fi
for side in B D; do
    diff -qr "$out/$side/$project/generated" "$out/$side"/target/release/build/perftest-kotlin-*/out
done
diff -qr "$out/"{B,D}/"$project/generated"

echo 'build,size,alignment,id,seq,value,flag,label' > "$out/layout.csv"
for side in "$@"; do
    (
        cd "$out/$side"
        cfg=()
        if [[ $side == A ]]; then cfg=(--cfg baseline); fi
        # Cargo can build more than one copy for build and runtime dependencies.
        for lib in target/release/deps/libperftest_flat-*.rlib; do
            rustc --edition 2021 -O "${cfg[@]}" -L dependency=target/release/deps \
                --extern "perftest_flat=$lib" "$here/layout.rs" -o layout
            ./layout
        done > offsets
        test "$(sort -u offsets | wc -l)" = 1
        echo "$side,$(head -1 offsets)" >> "$out/layout.csv"

        sed '/^private fun NativeHandle.closed()/q' Bench.kt > Recovery.kt
        cat "$here/Recovery.kt" >> Recovery.kt
        "${KOTLINC:-kotlinc}" -cp bench.jar Recovery.kt -d recovery.jar
        java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
            -cp bench.jar:recovery.jar RecoveryKt 2>&1 | tee recovery.log
        grep -Fxq 'RECOVERY OK' recovery.log
        for id in 0 1; do grep -Fq "expected labelled failure $id" recovery.log; done
        if grep -i warning recovery.log; then exit 1; fi
    )
done
cat "$out/layout.csv"
bash "$bench/integrated/check.sh" "$out"

#!/usr/bin/env bash
# Run from the repository root after recover.py --build.
set -euo pipefail
out=$(realpath "$1")
controls=examples/bench-jni-storage/take/Controls.kt
# Reuse the take and read loops without building the unrelated scalar library.
{
    echo 'import io.prebindgen.perftest.JniErrorHandler'
    echo 'import io.prebindgen.perftest.labelled.*'
    echo 'import io.prebindgen.perftest.labelled.LabelledPayload as Payload'
    sed -e 's/bench.ownedNew(42L, ::fail).use { owner ->/run {/' -e '/check(bench\./d' "$controls"
} > "$out/Writes.kt"

for side in develop candidate; do
    (
        cd "$out/callbacks/$side/source"
        profile=(--locked --offline --release --config profile.release.build-override.opt-level=3)
        c=examples/perftest-c
        generated=(target/release/build/perftest-c-*/out/labelled.h)
        for file in "$c"/generated/*; do
            cmp "$file" "${generated[0]%/*}/${file##*/}"
        done
        cc -std=gnu11 -Wall -Wextra -Werror -O3 -DNDEBUG "$c/c/labelled_storage.c" \
            -I"$c/generated" -L"$out/$side" -lperftest_c -Wl,-rpath,'$ORIGIN' -o "$out/$side/slots"
        "$out/$side/slots"
        cargo build "${profile[@]}" -p perftest-kotlin
        kotlin=examples/perftest-kotlin
        generated=(target/release/build/perftest-kotlin-*/out/kotlin)
        diff -r "$kotlin/generated/kotlin" "${generated[0]}"
        cmp "$kotlin/generated/bindings.rs" "${generated[0]%/*}/bindings.rs"
        if [[ $side == develop ]]; then
            kotlinc "${generated[0]}" "$kotlin/kotlin" "$out/Writes.kt" -include-runtime -d "$out/writes.jar"
        fi
        opts=(-Xcheck:jni -Djava.library.path=target/release -cp "$out/writes.jar")
        java "${opts[@]}" io.prebindgen.perftest.SmokeKt
        java "${opts[@]}" WritesKt check
    )
done

#!/usr/bin/env bash
# From the repository root, build both shipped fixtures in a fresh directory.
set -euo pipefail
mode=${2:-primary}
[[ $mode == primary || $mode == diagnostic ]]
export CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
bench=$(dirname "$(realpath "$0")")/..
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
for side in A B; do
    case $side in
        A) rev=2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0 ;;
        B) rev=10ab1731e6b995e087aa0b46139533c03d6bf5a3 ;;
    esac
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$bench/B.lock.snapshot" Cargo.lock
        if [[ $mode == diagnostic ]]; then
            cp -r examples/perftest-kotlin/generated probe
            python3 "$bench/isolation/instrument.py"
            sed -i 's|^include!.*|include!("../../../probe/bindings.rs");|' \
                examples/perftest-kotlin/src/lib.rs
        fi
        cargo build --locked --offline --release -p perftest-kotlin
        cmp Cargo.lock "$bench/B.lock.snapshot"
        generated=(target/release/build/perftest-kotlin-*/out)
        diff -qr examples/perftest-kotlin/generated "$generated"
    )
done

# Both archives use the develop imports. Keep the original mixed loop intact.
for side in A B; do
    (
        cd "$out/$side"
        cat > Bench.kt <<'KT'
import io.prebindgen.perftest.NativeHandle
import io.prebindgen.perftest.JniErrorHandler
import io.prebindgen.perftest.labelled.*
import io.prebindgen.perftest.labelled.LabelledPayload as Payload

private fun NativeHandle.closed() = isClosed
KT
        sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
             /"time" -> timeCalls()/a\    "batch" -> timeBatches()' "$bench/Bench.kt" >> Bench.kt
        cat "$bench/isolation/Batch.kt" >> Bench.kt
        kotlin=(target/release/build/perftest-kotlin-*/out/kotlin)
        if [[ $mode == diagnostic ]]; then kotlin=(probe/kotlin); fi
        "${KOTLINC:-kotlinc}" "${kotlin[@]}" \
            examples/perftest-kotlin/kotlin/io/prebindgen/perftest/NativeLibrary.kt \
            Bench.kt -include-runtime -d bench.jar
    )
done
(cd "$out" && sha256sum {A,B}/{bench.jar,target/release/libperftest_kotlin.so} > sha256.txt)

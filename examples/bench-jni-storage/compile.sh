#!/usr/bin/env bash
set -euo pipefail
here=$(realpath "$(dirname "$0")")
out=$(realpath "$1")
for side in A B; do
    (
        cd "$out/$side"
        project=examples/perftest-kotlin
        if [[ $side == A ]]; then
            generated="$project/kotlin/generated"
            cat > Bench.kt <<'KT'
import io.prebindgen.perftest.*
import io.prebindgen.perftest.storage.*

private fun NativeHandle.closed() = isClosed()
KT
        else
            generated=(target/release/build/perftest-kotlin-*/out/kotlin)
            cat > Bench.kt <<'KT'
import io.prebindgen.perftest.NativeHandle
import io.prebindgen.perftest.JniErrorHandler
import io.prebindgen.perftest.labelled.*
import io.prebindgen.perftest.labelled.LabelledPayload as Payload

private fun NativeHandle.closed() = isClosed
KT
        fi
        cat "$here/Bench.kt" >> Bench.kt
        "${KOTLINC:-kotlinc}" "$generated" "$project/kotlin/io/prebindgen/perftest/NativeLibrary.kt" \
            Bench.kt -include-runtime -d bench.jar
    )
done

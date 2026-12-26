#!/usr/bin/env bash
# Use the release output and the shipped tests in the integrated archive.
set -euo pipefail
cd "$1/D"
generated=(target/release/build/perftest-kotlin-*/out)
project=examples/perftest-kotlin
diff -qr "$project/generated" "$generated"
native="$generated/kotlin/io/prebindgen/perftest/JNINative.kt"
grep -E 'call_labelled_storage_put_slice_.*ByteArray\?.*length: Int' "$native"
for op in by_take by_read; do
    grep -E "call_labelled_storage_put_${op}_.*HandleValidationFailure.Companion" "$native"
done
for pattern in '.as_slice()' 'labelled_storage_put_slice(' '.with_text_arg(' 'CallbackText::new'; do
    grep -nF "$pattern" "$generated/bindings.rs"
done

cat > Smoke.kt <<'KT'
import io.prebindgen.perftest.labelled.*

fun main() {
    checkLabelLengths()
    checkLabelledStorage()
    checkRetainedLabelledPayloads()
    checkRetainedLabelledRecovery()
    checkRetainedLabelledBatch()
    println("STORAGE OK")
}
KT
src="$project/kotlin/io/prebindgen/perftest"
"${KOTLINC:-kotlinc}" "$generated/kotlin" "$src/NativeLibrary.kt" \
    "$src/labelled/StorageSmoke.kt" Smoke.kt -include-runtime -d smoke.jar
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
    -jar smoke.jar 2>&1 | tee smoke.log
grep -Fxq 'STORAGE OK' smoke.log
grep -Fq 'expected labelled failure 0' smoke.log
grep -Fq 'expected labelled failure 1' smoke.log
if grep -i warning smoke.log; then exit 1; fi

# Compare the two generated batch functions and their native entry points.
cd ..
for side in B D; do
    generated=("$side"/target/release/build/perftest-kotlin-*/out)
    sed -n '/^public fun payloadVecHandlerNew(/,$p' \
        "$generated/kotlin/io/prebindgen/perftest/labelled/Functions.kt" > "$side/batch.kt"
    sed -n '/^pub unsafe .*fn Java_.*_1labelled_1payload_1vec_1handler_1new_/,/^}/p
            /^pub unsafe .*fn Java_.*_1labelled_1storage_1callback_1vec_/,/^}/p' \
        "$generated/bindings.rs" > "$side/batch.rs"
    test "$(grep -c '^public fun ' "$side/batch.kt")" = 2
    test "$(grep -c '^pub unsafe ' "$side/batch.rs")" = 2
done
cmp {B,D}/batch.kt
cmp {B,D}/batch.rs

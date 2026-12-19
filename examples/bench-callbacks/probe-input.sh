#!/usr/bin/env bash
# Diagnostic only for the two packed revisions in input-results.md.
# Use a fresh Linux run.py output per revision. The benchmark artifacts
# remain untouched. Compile the two halves of the generated takeBatch
# separately so the JVM can run either one on a prebuilt input.
set -euo pipefail
cd "$1"
deps=target/release/deps
cat > transfer.rs <<'RUST'
use prebindgen_jni_runtime::jni::{objects::{JByteArray, JClass}, JNIEnv};

#[no_mangle]
pub extern "system" fn Java_ProbeKt_copy(
    mut env: JNIEnv, _: JClass, array: JByteArray, length: i32,
) -> i32 {
    match prebindgen_jni_runtime::bulk::input(&mut env, &array, length) {
        Ok(bytes) => std::hint::black_box(&bytes).len() as i32,
        Err(_) => -1,
    }
}
RUST
libs=("$deps"/libprebindgen_jni_runtime-*.rlib)
files=(target/release/build/callback-bench-*/out/kotlin/bench/Functions.kt)
[[ ${#libs[@]} == 1 && ${#files[@]} == 1 ]]
rustc --edition=2021 -O --crate-type cdylib -L dependency="$deps" \
    --extern prebindgen_jni_runtime="${libs[0]}" transfer.rs
cat > Probe.kt <<'KT'
import bench.*
@Volatile var retained: Any? = null
private external fun copy(bytes: ByteArray, length: Int): Int
private fun pack(values: List<Payload>): BulkWriter = run {
KT
f="${files[0]}"
sed -n '/^public fun takeBatch(/,/^val returnCapture/{ /^public fun/d; /^val returnCapture/d; s/return@run onError.run(failure.message)/error("failed")/g; p; }' "$f" >> Probe.kt
cat >> Probe.kt <<'KT'
    p0_w1_writer_state!!
}
private fun send(p0_w1_writer_state: BulkWriter, onError: JniErrorHandler<Long>): Long = run {
KT
sed -n '/^public fun takeBatch(/,/^public fun makeBatch(/{ /^public fun/d; p; }' "$f" | sed -n '/^val returnCapture/,$p' >> Probe.kt
cat >> Probe.kt <<'KT'
fun main(args: Array<String>) {
    System.loadLibrary("transfer")
    val rows = List(16) { i -> Payload(1000L + i, i, i + 0.5, i % 2 == 0, null) }
    val fail = JniErrorHandler<Long> { error("failed") }
    val frame = pack(rows)
    val n = 50000
    for (i in -10..8) {
        val t = kotlin.system.measureNanoTime {
            when (args[0]) {
                "snapshot" -> repeat(n) { retained = rows.toList() }
                "pack" -> repeat(n) { retained = pack(rows) }
                "transfer" -> repeat(n) { check(copy(frame.array, frame.length) == frame.length) }
                "send" -> repeat(n) { check(send(frame, fail) == 16L) }
                "full" -> repeat(n) { check(takeBatch(rows, fail) == 16L) }
            }
        }
        if (i >= 0) println(t.toDouble()/n)
    }
}
KT
kotlinc -Xfriend-paths=bench.jar -cp bench.jar Probe.kt -d probe.jar
for part in snapshot pack transfer send full; do
    echo "$part"
    taskset -c "${CPUS:-4,6,8,10}" java -Xms256m -Xmx256m \
        -Djava.library.path=.:target/release -cp bench.jar:probe.jar ProbeKt "$part" | paste -sd,
done

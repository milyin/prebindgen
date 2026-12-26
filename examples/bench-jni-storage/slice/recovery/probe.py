"""Generate diagnostics in a disposable archive of either packed implementation."""
from pathlib import Path
import sys

project = Path(sys.argv[1]) / "examples/perftest-kotlin"
generated = project / "generated"
package = generated / "kotlin/io/prebindgen/perftest"
native = "call_labelled_storage_put_slice_80045d16fb6b2c09"
symbol = "Java_io_prebindgen_perftest_JNINative_" + native.replace("_", "_1")
source = (generated / "bindings.rs").read_text()
start = source.rindex("#[no_mangle]", 0, source.index(symbol))
entry = source[start:source.index("\n}", start) + 2]
functions = (package / "labelled/Functions.kt").read_text()
# The pack loop also contains braces at column zero.
body = functions.split("public fun storagePutSlice(", 1)[1].split(" = run {", 1)[1].split("public fun storageGet(", 1)[0]
pack, send = body.split("val returnCapture =", 1)
send = "val returnCapture =" + send
declaration = next(line.strip() for line in (package / "JNINative.kt").read_text().splitlines()
                   if "fun " + native in line).removeprefix("@JvmStatic ")

# Work on the same live handle under the generated lock. Only the diagnostic
# transfer and decode calls stop short of replacing its contents.
kt = """import io.prebindgen.perftest.*
import io.prebindgen.perftest.labelled.*

@Volatile private var sink: Any? = null
private val fail = JniErrorHandler<Nothing> { error(it ?: "failed") }
private fun pack(payloads: List<LabelledPayload>): BulkWriter = run {
""" + pack.replace("onError.run", "fail.run") + "p1_w1_writer_state!!\n}\n"
rust = ""
for mode, cut, observed in (
    ("transfer", "let p1_w1_reader", "p1_w1_bytes"),
    ("decode", "let source_value", "__prebindgen_argument_1"),
    ("send", None, None),
):
    call = send
    if cut:
        prefix = entry[:entry.index(cut)]
        # Stop before reconstruction, including any untyped row temporaries.
        if mode == "transfer" and "let mut p1_w2_buffer" in prefix:
            start = prefix.index("let mut p1_w2_buffer")
            prefix = prefix[:start] + prefix[prefix.index("let p1_w2;") + len("let p1_w2;"):]
        suffix = entry[entry.index("let _: () = {"):]
        rust += (prefix + f"std::hint::black_box({observed});\n" + suffix).replace(
            symbol, "Java_ProbeKt_" + mode) + "\n"
        kt += "private " + declaration.replace(native, mode) + "\n"
        call = call.replace("io.prebindgen.perftest.JNINative." + native, mode)
    kt += f"""private fun {mode}(s: LabelledStorage, p1_w1_writer_state: BulkWriter,
                    onError: JniErrorHandler<Unit>): Unit = run {{
""" + call
with (project / "src/lib.rs").open("a") as out:
    out.write("\n" + rust)
kt += """
fun main(args: Array<String>) {
    val rows = (0 until 16).map { LabelledPayload(it.toLong(), it, it.toDouble(), it % 2 == 0, null) }
    val frame = pack(rows)
    storageNew(fail).use { s ->
        transfer(s, frame, fail)
        decode(s, frame, fail)
        check(storageGetVec(s, fail) == null)
        send(s, frame, fail)
        check(storageGetVec(s, fail) == rows)
        val count = if (args.single() == "check") 1 else 50000
        for (i in -10..8) {
            val start = System.nanoTime()
            when (args.single()) {
                "snapshot" -> repeat(count) { sink = rows.toList() }
                "pack" -> repeat(count) { sink = pack(rows) }
                "transfer" -> repeat(count) { transfer(s, frame, fail) }
                "decode" -> repeat(count) { decode(s, frame, fail) }
                "send" -> repeat(count) { send(s, frame, fail) }
                "full", "check" -> repeat(count) { storagePutSlice(s, rows, fail) }
                else -> error("unknown probe")
            }
            val elapsed = System.nanoTime() - start
            if (i >= 0) println(elapsed)
            check(storageGetVec(s, fail) == rows)
        }
    }
}
"""
(project / "Probe.kt").write_text(kt)

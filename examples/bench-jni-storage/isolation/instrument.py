"""Insert clocks in benchmark-only copies of the matching generated sources."""
from pathlib import Path


def insert(path, start, before, code):
    source = path.read_text()
    position = source.index(before, source.index(start))
    path.write_text(source[:position] + code + source[position:])


# Measure the writer through the final range, before allocating the Java array.
rust = Path("probe/bindings.rs")
handler = "_1labelled_1payload_1vec_1handler_1new_"
insert(rust, handler, "let mut callback_arg_0_w0_writer", """
    let packing_start = std::time::Instant::now();
""")
insert(rust, handler, "let callback_arg_0_w0 =", """
    let elapsed = packing_start.elapsed().as_nanos() as u64;
    std::thread_local! {
        static PACK: std::cell::Cell<(u32, u64)> = const { std::cell::Cell::new((0, 0)) };
    }
    PACK.with(|totals| {
        let (count, ns) = totals.get();
        if count == 999 {
            eprintln!("pack,{}", ns + elapsed);
            totals.set((0, 0));
        } else {
            totals.set((count + 1, ns + elapsed));
        }
    });
""")

# Time the reader and construction of the decoded list, excluding user code.
kotlin = Path("probe/kotlin/io/prebindgen/perftest/labelled/Functions.kt")
handler = "public fun payloadVecHandlerNew("
insert(kotlin, handler, '@Suppress(', """
    private var decoded = 0
    private var decodingNs = 0L
""")
insert(kotlin, handler, "callbackOutput0_bulkReader = io.", """
    val decodingStart = System.nanoTime()
""")
insert(kotlin, "val decodingStart = System.nanoTime()",
       "} catch (failure: Throwable)", """
    decodingNs += System.nanoTime() - decodingStart
    if (++decoded == 1000) {
        System.err.println("decode,$decodingNs")
        decoded = 0
        decodingNs = 0L
    }
""")

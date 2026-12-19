package io.prebindgen.perftest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface PayloadListCallback {
    public fun run(arg0_0: kotlin.collections.List<io.prebindgen.perftest.Payload>)
}

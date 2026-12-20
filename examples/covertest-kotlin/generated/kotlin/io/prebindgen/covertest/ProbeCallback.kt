package io.prebindgen.covertest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface ProbeCallback {
    public fun run(arg0_0: Long, arg0_1: io.prebindgen.covertest.model.Lookup?)
}

package io.prebindgen.covertest.resources

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface QueryCallback {
    public fun run(arg0_0: io.prebindgen.covertest.resources.ZBytes?, arg0_1: io.prebindgen.covertest.resources.ZBytes?, arg0_2: io.prebindgen.covertest.resources.Query)
}

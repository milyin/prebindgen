package io.prebindgen.covertest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface ReplyCallback {
    public fun run(arg0_0: io.prebindgen.covertest.resources.ZBytes?)
}

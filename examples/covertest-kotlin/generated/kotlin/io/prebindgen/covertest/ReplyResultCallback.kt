package io.prebindgen.covertest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface ReplyResultCallback {
    public fun run(arg0_0: Boolean, arg0_1: Boolean, arg0_2: io.prebindgen.covertest.resources.ZBytes?, arg0_3: io.prebindgen.covertest.resources.ZBytes?, arg0_4: io.prebindgen.covertest.resources.ZBytes?)
}

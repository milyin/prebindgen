package io.prebindgen.covertest.resources

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface QueryCallback {
    public fun run(arg0_0: String, arg0_1: String, arg0_2: io.prebindgen.covertest.resources.ZBytes?, arg0_3: Boolean, arg0_4: Int?, arg0_5: ByteArray?, arg0_6: io.prebindgen.covertest.resources.ZBytes?, arg0_7: io.prebindgen.covertest.resources.ReplyKeyExpr, arg0_8: io.prebindgen.covertest.resources.Query)
}

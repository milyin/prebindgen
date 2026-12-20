package io.prebindgen.covertest.model

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface ReportCallback {
    public fun run(arg0_0: Long, arg0_1: Double, arg0_2: Long?, arg0_3: Long?, arg0_4: Long, arg0_5: Long, arg0_6: io.prebindgen.covertest.model.Lookup, arg0_7: String)
}

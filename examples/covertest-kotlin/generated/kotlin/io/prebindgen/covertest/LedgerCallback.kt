package io.prebindgen.covertest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface LedgerCallback {
    public fun run(arg0_0: Boolean, arg0_1: Long?, arg0_2: Double?, arg0_3: Long?, arg0_4: Long?, arg0_5: Long?, arg0_6: Long?, arg0_7: io.prebindgen.covertest.model.Lookup?, arg0_8: String?, arg0_9: Boolean, arg0_10: Long?, arg0_11: Double?, arg0_12: Long?, arg0_13: Long?, arg0_14: Long?, arg0_15: Long?, arg0_16: io.prebindgen.covertest.model.Lookup?, arg0_17: String?)
}

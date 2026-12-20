package io.prebindgen.covertest.model

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface LookupCallback {
    public fun run(arg0_0: io.prebindgen.covertest.model.Lookup)
}

package io.prebindgen.covertest

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface StorageCallback {
    public fun run(arg0_0: io.prebindgen.covertest.Storage)
}

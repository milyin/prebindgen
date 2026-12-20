package io.prebindgen.perftest.labelled

/** Invoked by Rust, possibly from a native worker thread. */
public fun interface LabelledPayloadCallback {
    public fun run(arg0_0: io.prebindgen.perftest.labelled.LabelledPayload)
}

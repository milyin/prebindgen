package io.prebindgen.covertest.model

public data class HoldPolicy(
    public val hold: io.prebindgen.covertest.model.Hold,
    public val grace: io.prebindgen.covertest.model.Hold?
)

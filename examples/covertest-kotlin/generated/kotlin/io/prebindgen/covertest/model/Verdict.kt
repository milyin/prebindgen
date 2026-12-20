package io.prebindgen.covertest.model

/** Close each handle member explicitly. Copies share the same handle objects. */
public data class Verdict(
    public val id: kotlin.Long,
    public val outcome: io.prebindgen.covertest.model.Lookup
)

package io.prebindgen.covertest

/** Close each handle member explicitly. Copies share the same handle objects. */
public data class Holder(
    public val tag: kotlin.Long,
    public val summary: io.prebindgen.covertest.analytics.SummaryValue
)

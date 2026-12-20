package io.prebindgen.perftest.labelled

public data class LabelledPayload(
    public val id: kotlin.Long,
    public val seq: kotlin.Int,
    public val `value`: kotlin.Double,
    public val flag: kotlin.Boolean,
    public val label: kotlin.String?
)

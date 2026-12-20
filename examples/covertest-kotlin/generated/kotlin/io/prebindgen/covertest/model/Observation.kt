package io.prebindgen.covertest.model

public data class Observation(
    public val id: kotlin.Long,
    public val reading: io.prebindgen.covertest.model.Reading,
    public val fallback: io.prebindgen.covertest.model.Reading?,
    public val note: kotlin.String
)

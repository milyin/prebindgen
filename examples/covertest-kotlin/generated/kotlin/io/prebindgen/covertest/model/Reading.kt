package io.prebindgen.covertest.model

public sealed interface Reading {
public data object Missing : io.prebindgen.covertest.model.Reading
public data class Exact(
    public val v0: kotlin.Long
) : io.prebindgen.covertest.model.Reading
public data class Range(
    public val low: kotlin.Long,
    public val high: kotlin.Long
) : io.prebindgen.covertest.model.Reading
public data class Labeled(
    public val v0: kotlin.String,
    public val v1: io.prebindgen.covertest.enums.Priority
) : io.prebindgen.covertest.model.Reading
public data class Companion(
    public val v0: kotlin.Long
) : io.prebindgen.covertest.model.Reading
}

package io.prebindgen.covertest

public data class WrappedFields(
    public val id: kotlin.Long,
    public val boxed: kotlin.Long?,
    public val plain: kotlin.Long?,
    public val boxed_enum: io.prebindgen.covertest.enums.Priority,
    public val plain_enum: io.prebindgen.covertest.enums.Priority
)

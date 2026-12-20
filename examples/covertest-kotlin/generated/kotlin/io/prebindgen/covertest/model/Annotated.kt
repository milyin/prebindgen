package io.prebindgen.covertest.model

public data class Annotated(
    public val payload: io.prebindgen.covertest.collections.Payload,
    public val alternate: io.prebindgen.covertest.collections.Payload?,
    public val ttl: kotlin.Long?,
    public val priority: io.prebindgen.covertest.enums.Priority?
)

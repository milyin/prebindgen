package io.prebindgen.covertest.collections

public interface PayloadApi {
    public val id: kotlin.Long
    public val seq: kotlin.Int
    public val `value`: kotlin.Double
    public val flag: kotlin.Boolean
}

public data class Payload(
    public override val id: kotlin.Long,
    public override val seq: kotlin.Int,
    public override val `value`: kotlin.Double,
    public override val flag: kotlin.Boolean
) : PayloadApi, io.prebindgen.covertest.Timestamped

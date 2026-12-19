package io.prebindgen.covertest.model

public data class BlobValue(
    public val stamp: io.prebindgen.covertest.model.Stamp,
    public val id: kotlin.ByteArray,
    public val chunks: kotlin.collections.List<kotlin.ByteArray>
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is BlobValue &&
            this.stamp == other.stamp &&
            this.id.contentEquals(other.id) &&
            this.chunks.size == other.chunks.size && kotlin.run { val iter0 = other.chunks.iterator(); this.chunks.all { x0 -> val y0 = iter0.next(); x0.contentEquals(y0) } })
    override fun hashCode(): kotlin.Int = 31 * (31 * (this.stamp.hashCode()) + this.id.contentHashCode()) + this.chunks.fold(1) { acc0, x0 -> 31 * acc0 + x0.contentHashCode() }
    override fun toString(): kotlin.String = "BlobValue(stamp=${this.stamp}, id=${this.id.contentToString()}, chunks=${this.chunks.joinToString(", ", "[", "]") { x0 -> x0.contentToString() }})"
}

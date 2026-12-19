package io.prebindgen.covertest.model

public data class ChunkScores(
    public val chunks: kotlin.collections.List<kotlin.ByteArray>,
    public val f: kotlin.Float?,
    public val d: kotlin.Double?,
    public val kotlin: kotlin.Int
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is ChunkScores &&
            this.chunks.size == other.chunks.size && other.chunks.iterator().let { iter0 -> this.chunks.all { x0 -> val y0 = iter0.next(); x0.contentEquals(y0) } } &&
            (this.f?.equals(other.f) ?: (other.f == null)) &&
            (this.d?.equals(other.d) ?: (other.d == null)) &&
            this.kotlin == other.kotlin)
    override fun hashCode(): kotlin.Int = 31 * (31 * (31 * (this.chunks.fold(1) { acc0, x0 -> 31 * acc0 + x0.contentHashCode() }) + this.f.hashCode()) + this.d.hashCode()) + this.kotlin.hashCode()
    override fun toString(): kotlin.String = "ChunkScores(chunks=${this.chunks.joinToString(", ", "[", "]") { x0 -> x0.contentToString() }}, f=${this.f}, d=${this.d}, kotlin=${this.kotlin})"
}

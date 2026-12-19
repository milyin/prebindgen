package io.prebindgen.covertest.model

public data class ChunkList(
    public val chunks: kotlin.collections.List<kotlin.ByteArray>
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is ChunkList &&
            this.chunks.size == other.chunks.size && other.chunks.iterator().let { iter0 -> this.chunks.all { x0 -> val y0 = iter0.next(); x0.contentEquals(y0) } })
    override fun hashCode(): kotlin.Int = this.chunks.fold(1) { acc0, x0 -> 31 * acc0 + x0.contentHashCode() }
    override fun toString(): kotlin.String = "ChunkList(chunks=${this.chunks.joinToString(", ", "[", "]") { x0 -> x0.contentToString() }})"
}

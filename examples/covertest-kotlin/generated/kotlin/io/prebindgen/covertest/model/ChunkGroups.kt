package io.prebindgen.covertest.model

public data class ChunkGroups(
    public val groups: kotlin.collections.List<kotlin.collections.List<kotlin.ByteArray?>?>?
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is ChunkGroups &&
            (if (this.groups == null || other.groups == null) this.groups === other.groups else this.groups.size == other.groups.size && other.groups.iterator().let { iter1 -> this.groups.all { x1 -> val y1 = iter1.next(); (if (x1 == null || y1 == null) x1 === y1 else x1.size == y1.size && y1.iterator().let { iter0 -> x1.all { x0 -> val y0 = iter0.next(); x0.contentEquals(y0) } }) } }))
    override fun hashCode(): kotlin.Int = (if (this.groups == null) 0 else this.groups.fold(1) { acc1, x1 -> 31 * acc1 + (if (x1 == null) 0 else x1.fold(1) { acc0, x0 -> 31 * acc0 + x0.contentHashCode() }) })
    override fun toString(): kotlin.String = "ChunkGroups(groups=${if (this.groups == null) "null" else this.groups.joinToString(", ", "[", "]") { x1 -> if (x1 == null) "null" else x1.joinToString(", ", "[", "]") { x0 -> x0.contentToString() } }})"
}

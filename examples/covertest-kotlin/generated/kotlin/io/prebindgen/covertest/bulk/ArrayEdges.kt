package io.prebindgen.covertest.bulk

public data class ArrayEdges(
    public val signed: kotlin.ByteArray,
    public val shorts: kotlin.ShortArray,
    public val floats: kotlin.FloatArray?,
    public val rows: kotlin.collections.List<kotlin.IntArray>
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is ArrayEdges &&
            this.signed.contentEquals(other.signed) &&
            this.shorts.contentEquals(other.shorts) &&
            this.floats.contentEquals(other.floats) &&
            this.rows.size == other.rows.size && other.rows.iterator().let { iter0 -> this.rows.all { x0 -> val y0 = iter0.next(); x0.contentEquals(y0) } })
    override fun hashCode(): kotlin.Int = 31 * (31 * (31 * (this.signed.contentHashCode()) + this.shorts.contentHashCode()) + this.floats.contentHashCode()) + this.rows.fold(1) { acc0, x0 -> 31 * acc0 + x0.contentHashCode() }
    override fun toString(): kotlin.String = "ArrayEdges(signed=${this.signed.contentToString()}, shorts=${this.shorts.contentToString()}, floats=${this.floats.contentToString()}, rows=${this.rows.joinToString(", ", "[", "]") { x0 -> x0.contentToString() }})"
}

package io.prebindgen.covertest.bulk

public data class Arrays(
    public val bytes: kotlin.ByteArray,
    public val shorts: kotlin.ShortArray,
    public val ints: kotlin.IntArray,
    public val longs: kotlin.LongArray,
    public val doubles: kotlin.DoubleArray,
    public val flags: kotlin.BooleanArray,
    public val raw: kotlin.LongArray
) {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is Arrays &&
            this.bytes.contentEquals(other.bytes) &&
            this.shorts.contentEquals(other.shorts) &&
            this.ints.contentEquals(other.ints) &&
            this.longs.contentEquals(other.longs) &&
            this.doubles.contentEquals(other.doubles) &&
            this.flags.contentEquals(other.flags) &&
            this.raw.contentEquals(other.raw))
    override fun hashCode(): kotlin.Int = 31 * (31 * (31 * (31 * (31 * (31 * (this.bytes.contentHashCode()) + this.shorts.contentHashCode()) + this.ints.contentHashCode()) + this.longs.contentHashCode()) + this.doubles.contentHashCode()) + this.flags.contentHashCode()) + this.raw.contentHashCode()
    override fun toString(): kotlin.String = "Arrays(bytes=${this.bytes.contentToString()}, shorts=${this.shorts.contentToString()}, ints=${this.ints.contentToString()}, longs=${this.longs.contentToString()}, doubles=${this.doubles.contentToString()}, flags=${this.flags.contentToString()}, raw=${this.raw.contentToString()})"
}

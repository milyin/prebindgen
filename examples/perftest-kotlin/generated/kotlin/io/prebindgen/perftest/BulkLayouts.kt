package io.prebindgen.perftest

internal object BulkLayouts {
private val data = JNINative.bulkLayouts()
init { require(data.size == 30 && data[0] == 1L && data[1] == 4326803968065826683L && data[2] in 0L..1L && (data[3] == 4L || data[3] == 8L)) { "incompatible bulk layout catalogue" } }
val byteOrder = if(data[2] == 0L) java.nio.ByteOrder.LITTLE_ENDIAN else java.nio.ByteOrder.BIG_ENDIAN
val r112cc4c6f3f785e3 = read(4, intArrayOf(16))
val r5368cecd8a9ce035 = read(7, intArrayOf(16))
val r6d8fe0e27c2ccf61 = read(10, intArrayOf(8, 4, 8, 1, 4, 16))
val r79427dd643a1b061 = read(18, intArrayOf(16))
val r7bf5c71332a16abd = read(21, intArrayOf(8, 4, 8, 1))
val r963ae3ba49e0cb2b = read(27, intArrayOf(16))
private fun read(at: Int, widths: IntArray): BulkLayout {
val size = data[at]; val alignment = data[at + 1]
require(size > 0 && size <= Int.MAX_VALUE && alignment > 0 && alignment <= Int.MAX_VALUE && (alignment and (alignment - 1)) == 0L && size % alignment == 0L) { "invalid bulk record layout" }
val offsets = IntArray(widths.size) { i -> val value = data[at + 2 + i]; require(value >= 0 && value <= size - widths[i]) { "invalid bulk field offset" }; value.toInt() }
return BulkLayout(size.toInt(), alignment.toInt(), offsets)
}
}

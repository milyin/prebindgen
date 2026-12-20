import bench.*
import kotlin.system.measureNanoTime

private val onError = JniErrorHandler<Nothing> { error(it ?: "native error") }

// As in the original benchmark, both children at each level share a subtree.
private fun ones(): ObjectBoundary32 {
    val leaf = ObjectBoundaryLeaf(1L)
    val two = ObjectBoundary2(leaf, leaf)
    val four = ObjectBoundary4(two, two)
    val eight = ObjectBoundary8(four, four)
    val sixteen = ObjectBoundary16(eight, eight)
    return ObjectBoundary32(sixteen, sixteen)
}

private fun half(values: LongIterator): ObjectBoundary32 {
    fun leaf() = ObjectBoundaryLeaf(values.nextLong())
    fun two() = ObjectBoundary2(leaf(), leaf())
    fun four() = ObjectBoundary4(two(), two())
    fun eight() = ObjectBoundary8(four(), four())
    fun sixteen() = ObjectBoundary16(eight(), eight())
    return ObjectBoundary32(sixteen(), sixteen())
}

private inline fun <T> runPath(
    args: Array<String>,
    root: (ObjectBoundary32, ObjectBoundary32) -> T,
    sum: (T) -> Long
) {
    val shared = ones()
    val input = root(shared, shared)
    if (args[1] == "check") {
        val values = LongArray(64) { (if (it % 2 == 0) 5L else -3L) * (1L shl 32) + it }
        val leaves = values.iterator()
        val distinct = root(half(leaves), half(leaves))
        repeat(2) {
            val a = sum(input)
            val b = sum(distinct)
            check(a == 64L && b == values.sum())
            println("ones=$a distinct=$b")
        }
        repeat(64) { index ->
            val single = LongArray(64).also { it[index] = 1L }.iterator()
            check(sum(root(half(single), half(single))) == 1L)
        }
        println("single=64 OK")
        return
    }

    val (warmups, batches, count) = args.drop(1).map(String::toInt)
    for (pass in -warmups until batches) {
        var sink = 0L
        val elapsed = measureNanoTime {
            repeat(count) { sink += sum(input) }
        }
        check(sink == 64L * count)
        println("$pass,$count,$sink,$elapsed")
    }
}

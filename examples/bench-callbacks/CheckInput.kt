// Separate validation JVM for the generated packed list bindings.
import bench.*

private fun <T> once(rows: List<T>): List<T> = object : AbstractList<T>() {
    private val seen = BooleanArray(rows.size)
    override val size get() = rows.size
    override fun get(index: Int): T {
        check(!seen[index])
        seen[index] = true
        return rows[index]
    }
}

fun main() {
    val rows = List(16) { i ->
        val label = when (i % 4) {
            0 -> null
            1 -> ""
            2 -> "世界\u0000🦀$i"
            else -> "é".repeat(1024)
        }
        Payload(i.toLong(), -i, i + 0.5, i % 2 == 0, label)
    }
    for (input in listOf(emptyList(), rows.take(1), rows, rows.reversed(), rows.map { it.copy(label = null) })) {
        check(takeBatch(once(input)) == input.size.toLong())
        check(echoBatch(once(input)) == input)
    }
    val invalid = rows.dropLast(1) + rows.last().copy(label = "\uD800")
    var failures = 0
    check(takeBatch(once(invalid)) { message ->
        check(message?.contains("UTF-16") == true)
        failures++
        -1L
    } == -1L)
    check(failures == 1)
    check(runCatching { echoBatch(invalid) }.exceptionOrNull() is IllegalArgumentException)
    check(takeBatch(rows) == rows.size.toLong())
    check(echoBatch(rows) == rows)
    println("INPUT OK")
}

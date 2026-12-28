// The runner prepends Bench.kt's imports and closed-state accessor for each API.
fun main() {
    val fail = JniErrorHandler<Nothing> { throw IllegalArgumentException(it) }
    val rows = List(16) { i ->
        Payload(i.toLong(), -i, i + 0.5, i % 2 == 0, listOf("café", null, "", "text")[i % 4])
    }
    val expected = rows.map { it.copy() }
    val storage = storageNew(fail)
    val snapshots = storage.use { s ->
        check(storageGet(s, fail) == null && storageGetVec(s, fail) == null)
        storagePutSlice(s, rows, fail)
        val first = checkNotNull(storageGet(s, fail))
        val batch = checkNotNull(storageGetVec(s, fail))
        val again = checkNotNull(storageGetVec(s, fail))
        check(first == expected.first() && batch == expected && again == expected)
        check(first !== batch.first() && batch !== again)
        check(batch.indices.all { batch[it] !== again[it] })

        val replacement = rows[1]
        storagePutByTake(s, replacement, fail)
        check(storageGet(s, fail) == replacement && storageGetVec(s, fail) == listOf(replacement))
        check(first == expected.first() && batch == expected && again == expected)
        storagePutSlice(s, emptyList(), fail)
        check(storageGet(s, fail) == null && storageGetVec(s, fail) == null)
        storagePutSlice(s, rows.reversed(), fail)
        check(storageGet(s, fail) == expected.last() && storageGetVec(s, fail) == expected.reversed())
        Triple(first, batch, again)
    }
    check(storage.closed())
    val (first, batch, again) = snapshots
    check(first == expected.first() && batch == expected && again == expected)
    println("SNAPSHOTS OK")
}

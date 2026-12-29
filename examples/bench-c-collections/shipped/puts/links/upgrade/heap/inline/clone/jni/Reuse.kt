// Compile against each caller's generated types with Bench.kt's imports.
fun main() {
    val fail = JniErrorHandler<Nothing> { throw IllegalArgumentException(it) }
    val labels = listOf(null, "", "café", "a\u0000b", "🌿")
    val rows = MutableList(16) { i -> Payload(i.toLong(), -i, i + 0.5, i % 2 == 0, labels[i % labels.size]) }
    val expected = rows.map { it.copy() }
    val storage = storageNew(fail)
    val saved = storage.use { s ->
        storagePutSlice(s, rows, fail)
        rows.reverse()
        rows.clear()
        val snapshot = checkNotNull(storageGetVec(s, fail))
        check(snapshot == expected && storageGet(s, fail) == expected.first())
        for (label in labels) {
            val p = Payload(42L, 7, 3.5, true, label)
            val original = p.copy()
            repeat(100) {
                storagePutByTake(s, p, fail)
                check(p == original && storageGet(s, fail) == original)
            }
            storagePutByRead(s, p, fail)
            check(p == original && storageGetVec(s, fail) == listOf(original))
        }
        storagePutSlice(s, rows, fail)
        check(storageGet(s, fail) == null && storageGetVec(s, fail) == null)
        snapshot
    }
    check(storage.closed() && saved == expected)
    println("REUSE OK")
}

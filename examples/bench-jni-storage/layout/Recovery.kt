// The runner prepends the same imports and closed-state accessor as Bench.kt.
fun main() {
    val fail = JniErrorHandler<Nothing> { throw IllegalArgumentException(it) }
    val rows = listOf(null, "café", "", null).mapIndexed { i, label ->
        Payload(i.toLong(), i, i.toDouble(), true, label)
    }
    val seen = mutableListOf<Payload>()
    val storage = storageNew(fail)
    storage.use { s ->
        storagePutSlice(s, rows, fail)
        val handler = payloadHandlerNew({ row ->
            seen.add(row)
            if (seen.size <= 2) error("expected labelled failure ${row.id}")
        }, fail)
        handler.use { h ->
            repeat(2) { storageCallback(s, h, fail) }
            check(seen == rows + rows)
            check(storageGetVec(s, fail) == rows)
        }
        check(handler.closed())
    }
    check(storage.closed())
    println("RECOVERY OK")
}

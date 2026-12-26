fun main() {
    var sink = 0L
    storageNew(onError).held { s ->
        payloadHandlerNew({ sink += it.id }, onError).held { h ->
            val rows = listOf(emptyList(), listOf(single(null)), listOf(single(TEXT)),
                List(16) { single(null) }, List(16) { single(TEXT) })
            repeat(19) { pass ->
                for (i in if (pass % 2 == 0) rows.indices else rows.indices.reversed()) {
                    val input = rows[i]
                    storagePutSlice(s, input, onError)
                    val calls = if (input.size > 1) 2000 else 32000
                    val before = sink
                    measure("rows$i", calls, pass >= 10) { storageCallback(s, h, onError) }
                    check(sink - before == calls * input.size * 42L)
                }
            }
        }
    }
}

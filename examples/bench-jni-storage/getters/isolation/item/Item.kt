// Appended to Bench.kt. Reuse one handler for both labels and all passes.
private fun timeItems() {
    var sink = 0L
    val seeds = listOf(null, TEXT).map(::single)
    storageNew(onError).held { s ->
        payloadHandlerNew({ sink += it.id }, onError).held { item ->
            repeat(19) { pass ->
                for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                    val tag = if (i == 0) "null" else "text"
                    val seed = seeds[i]
                    storagePutByTake(s, seed, onError)
                    val before = sink
                    measure("item-$tag", 16000, pass >= 10) {
                        storageCallback(s, item, onError)
                    }
                    check(sink - before == 16000 * seed.id)
                }
            }
        }
    }
    check(sink == 19L * 2 * 16000 * 42)
    println("sink,$sink")
}

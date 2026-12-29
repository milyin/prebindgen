// Appended to the shared helpers in Bench.kt. Keep both stores read-only
// across warmup and measurement, including when the label order reverses.
private fun timeGets() {
    var sink = 0L
    storageNew(onError).held { absent ->
        storageNew(onError).held { present ->
            val seeds = listOf(single(null), single(TEXT))
            storagePutByTake(absent, seeds[0], onError)
            storagePutByTake(present, seeds[1], onError)
            repeat(19) { pass ->
                for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                    val tag = if (i == 0) "null" else "text"
                    val s = if (i == 0) absent else present
                    check(storageGet(s, onError) == seeds[i])
                    val before = sink
                    measure("get-$tag", 16000, pass >= 10) {
                        sink += storageGet(s, onError)!!.id
                    }
                    check(sink - before == 16000L * 42)
                    check(seeds[i] == single(if (i == 0) null else TEXT))
                    check(storageGet(s, onError) == seeds[i])
                }
            }
        }
    }
    check(sink == 19L * 2 * 16000 * 42)
    println("sink,$sink")
}

private fun checkGets() {
    for (label in listOf(null, TEXT)) {
        val seed = single(label)
        val storage = storageNew(onError)
        val (first, second) = storage.use { s ->
            check(storageGet(s, onError) == null)
            storagePutByTake(s, seed, onError)
            val a = storageGet(s, onError)!!
            val b = storageGet(s, onError)!!
            check(a !== seed && b !== seed && a !== b)
            val replacement = seed.copy(id = 43L, label = if (label == null) TEXT else null)
            storagePutByTake(s, replacement, onError)
            check(storageGet(s, onError) == replacement)
            check(a == seed && b == seed)
            storagePutByTake(s, seed, onError)
            check(storageGet(s, onError) == seed)
            a to b
        }
        check(storage.closed() && seed == single(label))
        check(first == seed && second == seed)
    }
}

fun main(args: Array<String>) = when (args.single()) {
    "check" -> { checkGets(); verify() }
    "get" -> timeGets()
    else -> error("expected check or get")
}

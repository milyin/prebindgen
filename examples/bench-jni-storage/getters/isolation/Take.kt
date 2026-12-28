// Appended to Bench.kt. Keep the seed and readback outside every timed region.
private fun timeTakes() {
    val seeds = listOf(null, TEXT).map(::single)
    storageNew(onError).held { s ->
        repeat(19) { pass ->
            for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                val tag = if (i == 0) "null" else "text"
                val seed = seeds[i]
                storagePutByTake(s, seed, onError)
                measure("take-$tag", 16000, pass >= 10) {
                    storagePutByTake(s, seed, onError)
                }
                check(storageGet(s, onError) == seed)
            }
        }
    }
    println("sink,0")
}

// The build prepends imports for the generated package and a closed-state accessor.
private val onError = JniErrorHandler<Nothing> { throw IllegalArgumentException(it) }
private const val TEXT = "hello, payload"

private fun single(label: String?) = Payload(42L, 7, 3.5, true, label)
private fun batch(label: String?) =
    (0 until 16).map { Payload(it.toLong(), it, it.toDouble(), it % 2 == 0, label) }

private inline fun <T : NativeHandle> T.held(block: (T) -> Unit) {
    try {
        use(block)
    } finally {
        check(closed())
    }
}

private fun verify() {
    val items = mutableListOf<Payload>()
    val batches = mutableListOf<List<Payload>>()
    storageNew(onError).held { s ->
        payloadHandlerNew({ items.add(it) }, onError).held { item ->
            payloadVecHandlerNew({ batches.add(it) }, onError).held { group ->
                fun expect(rows: List<Payload>) {
                    repeat(2) {
                        check(storageGet(s, onError) == rows.firstOrNull())
                        check(storageGetVec(s, onError) == rows.ifEmpty { null })
                        items.clear()
                        batches.clear()
                        storageCallback(s, item, onError)
                        storageCallbackVec(s, group, onError)
                        check(items == rows)
                        check(batches == listOf(rows))
                    }
                }
                expect(emptyList())
                for (label in listOf(null, TEXT)) {
                    val seed = single(label)
                    repeat(2) {
                        storagePutByTake(s, seed, onError)
                        check(seed == single(label))
                        expect(listOf(single(label)))
                    }
                    val input = batch(label)
                    storagePutSlice(s, input, onError)
                    expect(batch(label))
                    check(input == batch(label))
                }
                val mixed = batch(null).mapIndexed { i, p ->
                    p.copy(label = listOf("café", null, "", TEXT)[i % 4])
                }
                val saved = mixed.map { it.copy() }
                repeat(2) {
                    storagePutSlice(s, mixed, onError)
                    check(mixed == saved)
                    expect(saved)
                    storagePutSlice(s, emptyList(), onError)
                    expect(emptyList())
                }
            }
        }
    }
    println("OK")
}

private inline fun measure(name: String, calls: Int, report: Boolean, body: () -> Unit) {
    val start = System.nanoTime()
    repeat(calls) { body() }
    val elapsed = System.nanoTime() - start
    if (report) println("$name,$calls,$elapsed")
}

private fun timeCalls() {
    var sink = 0L
    storageNew(onError).held { s ->
        payloadHandlerNew({ sink += it.id }, onError).held { item ->
            payloadVecHandlerNew({ sink += it.size }, onError).held { group ->
                val labels = listOf(null, TEXT)
                val seeds = labels.map(::single)
                val inputs = labels.map(::batch)
                repeat(19) { pass ->
                    val report = pass >= 10
                    for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                        val tag = if (i == 0) "null" else "text"
                        val seed = seeds[i]
                        val input = inputs[i]
                        storagePutByTake(s, seed, onError)
                        measure("take-$tag", 16000, report) {
                            storagePutByTake(s, seed, onError)
                        }
                        check(storageGet(s, onError) == seed)
                        measure("get-$tag", 16000, report) {
                            sink += storageGet(s, onError)!!.id
                        }
                        measure("item-$tag", 16000, report) {
                            storageCallback(s, item, onError)
                        }
                        storagePutSlice(s, input, onError)
                        measure("slice-$tag", 1000, report) {
                            storagePutSlice(s, input, onError)
                        }
                        check(storageGetVec(s, onError) == input)
                        measure("vector-$tag", 1000, report) {
                            sink += storageGetVec(s, onError)!!.size
                        }
                        measure("batch-$tag", 1000, report) {
                            storageCallbackVec(s, group, onError)
                        }
                    }
                }
            }
        }
    }
    check(sink == 19L * 2 * 2 * (16000 * 42 + 1000 * 16))
    println("sink,$sink")
}

fun main(args: Array<String>) = when (args.single()) {
    "check" -> verify()
    "time" -> timeCalls()
    else -> error("expected check or time")
}

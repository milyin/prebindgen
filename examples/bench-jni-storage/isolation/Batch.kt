
// Appended to Bench.kt for the isolation run. Seed each label once, before warmup.
private fun timeBatches() {
    var sink = 0L
    storageNew(onError).held { absent ->
        storageNew(onError).held { present ->
            payloadVecHandlerNew({ sink += it.size }, onError).held { group ->
                storagePutSlice(absent, batch(null), onError)
                storagePutSlice(present, batch(TEXT), onError)
                repeat(19) { pass ->
                    for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                        val tag = if (i == 0) "null" else "text"
                        val s = if (i == 0) absent else present
                        measure("batch-$tag", 1000, pass >= 10) {
                            storageCallbackVec(s, group, onError)
                        }
                    }
                }
            }
        }
    }
    check(sink == 19L * 2 * 1000 * 16)
    println("sink,$sink")
}

private fun verifyBatches() {
    val delivered = mutableListOf<List<Payload>>()
    storageNew(onError).held { absent ->
        storageNew(onError).held { present ->
            payloadVecHandlerNew({ delivered.add(it) }, onError).held { group ->
                storagePutSlice(absent, batch(null), onError)
                storagePutSlice(present, batch(TEXT), onError)
                for (s in listOf(absent, present, present, absent)) {
                    storageCallbackVec(s, group, onError)
                }
                check(delivered == listOf(batch(null), batch(TEXT), batch(TEXT), batch(null)))
            }
        }
    }
}

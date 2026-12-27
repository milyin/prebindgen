// Appended to the mixed caller alongside isolation/Batch.kt.
private fun timeSlices() {
    val inputs = listOf(batch(null), batch(TEXT))
    storageNew(onError).held { s ->
        repeat(19) { pass ->
            for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                val tag = if (i == 0) "null" else "text"
                val input = inputs[i]
                storagePutSlice(s, input, onError)
                measure("slice-$tag", 1000, pass >= 10) {
                    storagePutSlice(s, input, onError)
                }
                check(storageGetVec(s, onError) == input)
            }
        }
    }
    // Like the mixed caller, puts have no return value to accumulate.
    println("sink,0")
}

private fun timeVectors() {
    var sink = 0L
    storageNew(onError).held { absent ->
        storageNew(onError).held { present ->
            storagePutSlice(absent, batch(null), onError)
            storagePutSlice(present, batch(TEXT), onError)
            repeat(19) { pass ->
                for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                    val tag = if (i == 0) "null" else "text"
                    val s = if (i == 0) absent else present
                    measure("vector-$tag", 1000, pass >= 10) {
                        sink += storageGetVec(s, onError)!!.size
                    }
                }
            }
        }
    }
    check(sink == 19L * 2 * 1000 * 16)
    println("sink,$sink")
}

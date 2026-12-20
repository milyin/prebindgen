package io.prebindgen.perftest.labelled

internal fun checkLabelledStorage() {
    val taken = LabelledPayload(42, 1, 1.0, false, "a")
    val source = LabelledPayload(43, 2, 2.0, true, null)
    val storage = storageNew()
    storage.use { s ->
        fun checkStored(rows: List<LabelledPayload>?, labels: List<String>) {
            // Neither getter nor the label filter may consume a stored box.
            repeat(2) {
                check(storageGet(s) == rows?.first())
                check(storageGetVec(s) == rows)
                check(storageLabels(s) == labels)
            }
        }

        checkStored(null, emptyList())
        storagePutByTake(s, taken)
        checkStored(listOf(taken), listOf("a"))

        storagePutByRead(s, source)
        checkStored(listOf(source), emptyList())
        val labelled = source.copy(id = -7, label = "café")
        val original = labelled.copy()
        storagePutByRead(s, labelled)
        check(labelled == original)
        checkStored(listOf(original), listOf("café"))
        storagePutByTake(s, source)
        checkStored(listOf(source), emptyList())

        val emptyText = taken.copy(id = 1, label = "")
        storagePutByTake(s, emptyText)
        checkStored(listOf(emptyText), listOf(""))

        // Reuse the shared input. Empty text and repeated labels survive filtering.
        val batch = listOf(labelled, source, emptyText, taken)
        val labels = listOf("café", "", "a")
        storagePutSlice(s, batch)
        checkStored(batch, labels)

        val appended = taken.copy(id = 4, label = "café")
        check(storagePutOpt(s, appended))
        checkStored(batch + appended, labels + "café")
        check(!storagePutOpt(s, null))
        checkStored(batch + appended, labels + "café")

        storagePutSlice(s, emptyList())
        checkStored(null, emptyList())
    }
    check(storage.isClosed)

    // Leave a label in storage when the caller fails.
    val populated = storageNew()
    val failure = IllegalStateException("expected client failure")
    val thrown = runCatching {
        populated.use { s ->
            storagePutByTake(s, taken)
            check(storageGet(s) == taken)
            throw failure
        }
    }.exceptionOrNull()
    check(thrown === failure)
    check(populated.isClosed)
}

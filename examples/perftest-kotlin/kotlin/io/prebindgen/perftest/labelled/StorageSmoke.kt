package io.prebindgen.perftest.labelled

import io.prebindgen.perftest.JniErrorHandler

internal fun checkLabelLengths() {
    val boom = JniErrorHandler<Long?> { message -> error("Unexpected labelLen failure: $message") }
    val cases = listOf(null to null, "" to 0L, "abcd" to 4L, "é" to 2L)
    storageNew().use { s ->
        for ((label, expected) in cases) {
            val source = LabelledPayload(42, 1, 1.0, false, label)
            val original = source.copy()
            repeat(2) { check(source.labelLen(boom) == expected) }

            storagePutByRead(s, source)
            val stored = checkNotNull(storageGet(s))
            check(stored == original)
            repeat(2) { check(stored.labelLen(boom) == expected) }
            check(source == original)
            check(source.labelLen() == expected)
        }
    }
}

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

internal fun checkRetainedLabelledPayloads() {
    val rows = List(5_000) { id ->
        LabelledPayload(id.toLong(), id, id.toDouble(), false, if (id % 2 == 0) "L$id" else null)
    }
    // JNI reports and clears callback exceptions. Only collect here and check on return.
    val received = ArrayList<LabelledPayload>(20_000)
    val storage = storageNew()
    storage.use { s ->
        storagePutSlice(s, rows)
        val handler = payloadHandlerNew({ row -> received.add(row) })
        handler.use { h ->
            repeat(4) { pass ->
                storageCallback(s, h)
                check(received.size == (pass + 1) * rows.size) {
                    "After delivery ${pass + 1} received ${received.size} callbacks"
                }
            }
        }
        check(handler.isClosed)
    }
    check(storage.isClosed)

    received.forEachIndexed { index, row ->
        val expected = rows[index % rows.size]
        check(row == expected) { "Callback $index expected $expected, got $row" }
    }
    check(received.size == 20_000)
    check(received.count { it.label != null } == 10_000)
    check(received.sumOf { it.id } == 49_990_000L)
}

// Exercise both absent and guarded string arguments, including a throw before the
// next row and a second invocation using the same two live owners.
internal fun checkRetainedLabelledRecovery() {
    val rows = listOf(null, "café", "", null).mapIndexed { i, label ->
        LabelledPayload(i.toLong(), i, i.toDouble(), true, label)
    }
    val seen = mutableListOf<LabelledPayload>()
    val storage = storageNew()
    storage.use { s ->
        var locked = true
        lateinit var handler: LabelledPayloadHandler
        handler = payloadHandlerNew({ row ->
            locked = locked && Thread.holdsLock(s) && Thread.holdsLock(handler)
            seen.add(row)
            if (seen.size <= 2) throw IllegalStateException("expected labelled failure ${row.id}")
        })
        handler.use { h ->
            storageCallback(s, h)
            check(seen.isEmpty())
            storagePutSlice(s, rows)
            repeat(2) { storageCallback(s, h) }
            check(locked && seen == rows + rows)
        }
        check(handler.isClosed)
    }
    check(storage.isClosed)
}

internal fun checkRetainedLabelledBatch() {
    val original = listOf(
        LabelledPayload(10, 1, 10.0, false, "a"),
        LabelledPayload(20, 2, 20.0, true, null),
        LabelledPayload(30, 3, 30.0, false, "ccc"),
    )
    val replacement = listOf(
        LabelledPayload(30, -1, 0.5, true, ""),
        LabelledPayload(10, 8, -1.25, false, null),
    )
    // Keep assertions outside the callback because JNI clears upcall exceptions.
    val received = mutableListOf<List<LabelledPayload>>()
    val storage = storageNew()
    storage.use { s ->
        val handler = payloadVecHandlerNew({ batch -> received.add(batch) })
        handler.use { h ->
            for (rows in listOf(original, replacement, emptyList())) {
                storagePutSlice(s, rows)
                check(received.isEmpty())
                storageCallbackVec(s, h)
                check(received == listOf(rows)) { "Expected one batch of $rows, got $received" }
                received.clear()

                check(storageGet(s) == rows.firstOrNull())
                check(storageGetVec(s) == rows.ifEmpty { null })
            }
        }
        check(handler.isClosed)
    }
    check(storage.isClosed)
}

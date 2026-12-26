package io.prebindgen.perftest.labelled

import io.prebindgen.perftest.BulkLayouts
import io.prebindgen.perftest.BulkWriter
import io.prebindgen.perftest.JNINative
import io.prebindgen.perftest.JniErrorHandler
import io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01
import io.prebindgen.perftest.withHandleLocks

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
        val emptyText = taken.copy(id = 1, label = "")
        val unicode = source.copy(seq = -8, value = -0.5, label = "café\u0000🚀")
        for (row in listOf(unicode, source, emptyText, taken)) {
            val saved = row.copy()
            repeat(2) {
                storagePutByTake(s, row)
                check(row == saved)
                checkStored(listOf(saved), listOfNotNull(saved.label))
            }
        }

        // Reuse the shared input. Empty text and repeated labels survive filtering.
        val batch = listOf(labelled, source, emptyText, taken)
        val labels = listOf("café", "", "a")
        storagePutSlice(s, batch)
        checkStored(batch, labels)

        // Reenter while the outer writer is still live. The failed frame must
        // be returned even if the user's error handler throws.
        val failure = IllegalStateException("expected packing handler failure")
        val thrown = runCatching {
            storagePutSlice(s, batch + taken.copy(label = "\uD800")) { message ->
                check(message?.contains("UTF-16") == true && !Thread.holdsLock(s))
                storagePutSlice(s, listOf(unicode))
                checkStored(listOf(unicode), listOfNotNull(unicode.label))
                throw failure
            }
        }.exceptionOrNull()
        check(thrown === failure)
        storagePutSlice(s, batch)
        checkStored(batch, labels)

        val appended = taken.copy(id = 4, label = "café")
        check(storagePutOpt(s, appended))
        checkStored(batch + appended, labels + "café")
        check(!storagePutOpt(s, null))
        checkStored(batch + appended, labels + "café")

        val rows = List(5_000) { i ->
            val text = when (i % 4) {
                0 -> null
                1 -> ""
                2 -> "世界\u0000🦀$i"
                else -> "café$i"
            }
            LabelledPayload(i.toLong(), -i, i + 0.5, i % 2 == 0, text)
        }
        val expected = rows.map { it.copy() }
        val once = object : AbstractList<LabelledPayload>() {
            private val seen = BooleanArray(rows.size)
            override val size get() = rows.size
            override fun get(index: Int): LabelledPayload {
                check(!seen[index])
                seen[index] = true
                return rows[index]
            }
        }
        storagePutSlice(s, once)
        val texts = expected.mapNotNull { it.label }
        checkStored(expected, texts)

        // A late packing error must leave the previous batch and handle usable.
        var errors = 0
        storagePutSlice(s, rows + taken.copy(label = "\uD800")) { message ->
            check(message?.contains("UTF-16") == true)
            errors++
        }
        check(errors == 1)
        checkStored(expected, texts)
        storagePutSlice(s, rows)
        check(rows == expected)
        checkStored(expected, texts)

        checkInvalidSliceFrames(s)
        checkStored(expected, texts)
        storagePutSlice(s, emptyList())
        checkStored(null, emptyList())
    }
    check(storage.isClosed)

    // Failure must leave the monitor before invoking a user handler. Reenter
    // the same generated write on the transferred owner, then retry normally.
    val moved = storageNew()
    moved.take().use { live ->
        var failures = 0
        for (stale in listOf(storage, moved)) {
            storagePutByTake(stale, taken) { message ->
                check(!message.isNullOrEmpty() && !Thread.holdsLock(stale))
                failures++
                storagePutByTake(live, taken)
            }
            check(storageGet(live) == taken)
            storagePutByTake(live, source)
            check(storageGet(live) == source)
        }
        check(failures == 2)
        check(runCatching { storagePutByRead(moved, source) }.exceptionOrNull() is IllegalArgumentException)
    }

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

// The public packer cannot produce invalid UTF-8. Exercise native failure
// after at least one boxed label has been built, with local and spilled rows.
private fun checkInvalidSliceFrames(s: LabelledStorage) {
    val root = BulkLayouts.r5368cecd8a9ce035
    val row = BulkLayouts.r6d8fe0e27c2ccf61
    // Checkout removes the spare until release. A smaller reuse sees a
    // fresh descriptor and no stale bytes, even after nested packing.
    val outer = BulkWriter.borrowRows(root.size, 2, row)
    val offset = outer.rows(2, row)
    outer.byte(offset, 42)
    val inner = BulkWriter.borrowRows(root.size, 1, row)
    check(inner.array !== outer.array)
    inner.release()
    check(outer.array[offset].toInt() == 42)
    outer.release()
    val reused = BulkWriter.borrowRows(root.size, 1, row)
    check(reused === outer && reused.length == root.size && reused.array.all { it.toInt() == 0 })
    reused.bytes(0, ByteArray(4096))
    reused.release()
    val small = BulkWriter.borrowRows(root.size, 1, row)
    check(small !== reused && small.array.size < 4096)
    small.release()

    fun reject(bytes: ByteArray, length: Int, reason: String) {
        val capture = Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
        try {
            withHandleLocks(s) {
                JNINative.call_labelled_storage_put_slice_80045d16fb6b2c09(s.raw, bytes, length, capture)
            }
            check(capture.status == 2 && capture.message?.contains(reason) == true)
        } finally {
            capture.release()
        }
    }

    reject(ByteArray(16), 17, "exceeds byte array")
    for (count in listOf(2, 64)) {
        val writer = BulkWriter.forRows(root.size, count, row)
        val start = writer.rows(count, row)
        writer.range(root.offsets[0], start, count)
        repeat(count) { i ->
            val at = start + i * row.size
            writer.int(at + row.offsets[4], 1)
            val byte = if (i == count - 1) 0xff else 0x61
            writer.bytes(at + row.offsets[5], byteArrayOf(byte.toByte()))
        }
        reject(writer.array, writer.length, "invalid UTF-8")
        reject(writer.array, writer.length - 1, "outside frame")
    }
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

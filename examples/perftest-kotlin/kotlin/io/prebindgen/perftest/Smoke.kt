package io.prebindgen.perftest

import io.prebindgen.perftest.storage.payloadHandlerNew
import io.prebindgen.perftest.storage.payloadVecHandlerNew
import io.prebindgen.perftest.storage.storageCallback
import io.prebindgen.perftest.storage.storageCallbackVec
import io.prebindgen.perftest.storage.storageGet
import io.prebindgen.perftest.storage.storageNew

private fun checkRetainedPayloadHandler() {
    val received = mutableListOf<Payload>()
    var failNext = false
    val callback = PayloadCallback { id, seq, value, flag ->
        received += Payload(id, seq, value, flag)
        if (failNext) {
            failNext = false
            throw IllegalStateException("expected retained Payload callback failure")
        }
    }
    storageNew().use { storage ->
        payloadHandlerNew(callback).use { handler ->
            storageCallback(storage, handler)
            check(received.isEmpty())

            val first = Payload(42, -1, 3.5, false)
            check(storagePutOpt(storage, true, first.id, first.seq, first.value, first.flag))
            storageCallback(storage, handler)
            check(received == listOf(first))

            // storagePutOpt appends. The second payload must still arrive even
            // when the first callback in the same native delivery throws.
            val second = Payload(-7, 8, 1.25, true)
            check(storagePutOpt(storage, true, second.id, second.seq, second.value, second.flag))
            failNext = true
            storageCallback(storage, handler)
            check(!failNext)
            check(received == listOf(first, first, second))

            storageCallback(storage, handler)
            check(received == listOf(first, first, second, first, second))
        }
    }
}

private fun checkRetainedBatch() {
    val records = listOf(
        Payload(10, -1, 3.5, false),
        Payload(20, 8, -1.25, true),
        Payload(30, 0, 0.5, false),
    )
    // Check outside the callback because JNI reports and clears upcall exceptions.
    val received = mutableListOf<List<Payload>>()
    val callback = PayloadListCallback { batch -> received.add(batch) }
    storageNew().use { storage ->
        payloadVecHandlerNew(callback).use { handler ->
            check(received.isEmpty())
            storageCallbackVec(storage, handler)
            check(received.single().isEmpty())

            for (record in records) {
                check(storagePutOpt(storage, true, record.id, record.seq, record.value, record.flag))
            }
            repeat(2) { index ->
                storageCallbackVec(storage, handler)
                check(received.size == index + 2)
                check(received.last() == records)
            }
        }
        storageGet(storage) { id, seq, value, flag ->
            val first = records.first()
            check(id == first.id && seq == first.seq && value == first.value && flag == first.flag)
        }
    }
}

// The benchmark operations remain disabled until their declarations are supported.
fun main() {
    repeat(100) {
        val storage = storageNew()
        check(!storage.isClosed)
        storage.close()
        storage.close()
        check(storage.isClosed)
    }
    payloadNew(Long.MIN_VALUE, Int.MAX_VALUE, 1.25, true) { id, seq, value, flag ->
        check(id == Long.MIN_VALUE && seq == Int.MAX_VALUE && value == 1.25 && flag)
    }
    storageNew().use { stored ->
        storageGet(stored) { id, seq, value, flag ->
            check(id == null && seq == null && value == null && flag == null)
        }
        check(!storagePutOpt(stored, false, 0, 0, 0.0, false))
        check(storagePutOpt(stored, true, 42, -1, 3.5, false))
        storageGet(stored) { id, seq, value, flag ->
            check(id == 42L && seq == -1 && value == 3.5 && flag == false)
        }
    }
    storageWithPayload(42, -1, 3.5, false).close()
    checkRetainedPayloadHandler()
    checkRetainedBatch()
    println("perftest-kotlin PASS: Payload construction, projection, retained item and batch callbacks and handle release")
}

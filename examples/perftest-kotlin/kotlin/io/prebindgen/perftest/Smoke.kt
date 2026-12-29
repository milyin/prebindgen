package io.prebindgen.perftest

import io.prebindgen.perftest.bytes.ENCODING_DEMO_BYTES
import io.prebindgen.perftest.bytes.ENCODING_DEMO_BYTES_ID
import io.prebindgen.perftest.bytes.ENCODING_DEMO_TEXT
import io.prebindgen.perftest.bytes.ENCODING_DEMO_TEXT_ID
import io.prebindgen.perftest.bytes.encodingFactoryCalls
import io.prebindgen.perftest.labelled.checkLabelLengths
import io.prebindgen.perftest.labelled.checkLabelledStorage
import io.prebindgen.perftest.labelled.checkRetainedLabelledBatch
import io.prebindgen.perftest.labelled.checkRetainedLabelledPayloads
import io.prebindgen.perftest.labelled.checkRetainedLabelledRecovery
import io.prebindgen.perftest.storage.payloadHandlerNew
import io.prebindgen.perftest.storage.payloadVecHandlerNew
import io.prebindgen.perftest.storage.storageCallback
import io.prebindgen.perftest.storage.storageCallbackVec
import io.prebindgen.perftest.storage.storageGet
import io.prebindgen.perftest.storage.storageGetVec
import io.prebindgen.perftest.storage.storageNew
import io.prebindgen.perftest.storage.storagePutByRead
import io.prebindgen.perftest.storage.storagePutByTake
import io.prebindgen.perftest.storage.storagePutSlice

private fun encodingNames(): Map<Int, String> = mapOf(
    ENCODING_DEMO_BYTES_ID to ENCODING_DEMO_BYTES,
    ENCODING_DEMO_TEXT_ID to ENCODING_DEMO_TEXT,
)

private fun checkEncodingConstants() {
    check(encodingFactoryCalls() == 0)
    check(ENCODING_DEMO_BYTES_ID == 7)
    check(encodingFactoryCalls() == 1)
    // Rebuild the map to read every property again, including a u16 above Short.MAX_VALUE.
    repeat(2) {
        check(encodingNames() == mapOf(7 to "demo/bytes", 40001 to "demo/text"))
        check(encodingFactoryCalls() == 4)
    }
}

private fun checkStorageReplacement() {
    storageNew().use { storage ->
        fun checkStored(expected: List<Payload>?) {
            check(storageGet(storage, build = ::Payload) == expected?.first())
            check(storageGetVec(storage) == expected)
        }

        checkStored(null)
        val taken = Payload(42, -1, 3.5, false)
        storagePutByTake(storage, taken)
        checkStored(listOf(taken))

        val source = Payload(-7, 8, -1.25, true)
        val original = source.copy()
        storagePutByRead(storage, source)
        check(source == original)
        checkStored(listOf(original))

        // Reuse the borrowed source in a different position in the batch.
        val batch = listOf(Payload(30, 2, 0.5, false), source, Payload(10, -3, 6.25, false))
        storagePutSlice(storage, batch)
        checkStored(batch)

        storagePutSlice(storage, emptyList())
        checkStored(null)
    }
}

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
        check(storageGet(storage, build = ::Payload) == records.first())
    }
}

// The benchmark operations remain disabled until their declarations are supported.
fun main() {
    checkEncodingConstants()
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
        check(storageGet(stored, build = ::Payload) == null)
        check(!storagePutOpt(stored, false, 0, 0, 0.0, false))
        check(storagePutOpt(stored, true, 42, -1, 3.5, false))
        check(storageGet(stored, build = ::Payload) == Payload(42L, -1, 3.5, false))
    }
    storageWithPayload(42, -1, 3.5, false).close()
    checkStorageReplacement()
    checkLabelLengths()
    checkLabelledStorage()
    checkRetainedPayloadHandler()
    checkRetainedLabelledBatch()
    checkRetainedLabelledPayloads()
    checkRetainedLabelledRecovery()
    checkRetainedBatch()
    println("perftest-kotlin PASS: Payload construction, projection, storage replacement, boxed labels, UTF-8 byte lengths and clear, 20,000 retained labelled callbacks, item recovery, batch callbacks and handle release")
}

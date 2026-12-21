package io.prebindgen.covertest

import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.storagePutSlice
import io.prebindgen.covertest.storage.storageGet
import io.prebindgen.covertest.storage.storageGetBulk
import io.prebindgen.covertest.storage.storageNew

internal fun checkOptionalBuilder() {
    val storage = storageNew()
    storage.use {
        // Choose the fallback after the call. Empty storage skips the builder.
        val label: String = storageGet(storage) { id, _, _, _ -> id.toString() } ?: "empty"
        check(label == "empty")

        // The constructor requires all four fields. Only the result can be null.
        var calls = 0
        fun build(id: Long, seq: Int, value: Double, flag: Boolean): Payload {
            calls++
            return Payload(id, seq, value, flag)
        }
        fun checkRead(expected: Payload?) {
            check(storageGet(storage, build = ::Payload) == expected)
            check(storageGetBulk(storage, build = ::Payload) == expected)

            val expectedCalls = if (expected == null) 0 else 1
            calls = 0
            check(storageGet(storage, build = ::build) == expected && calls == expectedCalls)
            calls = 0
            check(storageGetBulk(storage, build = ::build) == expected && calls == expectedCalls)
        }

        checkRead(null)
        val zero = Payload(0L, 0, 0.0, false)
        storagePutSlice(storage, listOf(zero))
        checkRead(zero)

        val next = Payload(42L, 7, 1.5, true)
        storagePutSlice(storage, listOf(next))
        checkRead(next)
        val failure = IllegalStateException("builder failed")
        val thrown = runCatching {
            storageGet<Unit>(storage) { _, _, _, _ ->
                check(storageGet(storage, build = ::Payload) == next)
                throw failure
            }
        }.exceptionOrNull()
        check(thrown === failure)
        check(storageGet(storage, build = ::Payload) == next)
    }

    var errors = 0
    val recovered = storageGet<Unit>(storage, onError = JniErrorHandler {
        errors++
        null
    }) { _, _, _, _ -> error("closed storage reached the builder") }
    check(recovered == null && errors == 1)
}

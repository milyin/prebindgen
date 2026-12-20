package io.prebindgen.covertest

import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.storagePutSlice
import io.prebindgen.covertest.storage.storageGet
import io.prebindgen.covertest.storage.storageGetIfPresent
import io.prebindgen.covertest.storage.storageNew

internal fun checkOptionalBuilder() {
    storageNew().use { storage ->
        // The default builder runs even for empty storage, so it can supply a fallback.
        val label: String = storageGet(storage) { id, _, _, _ -> id?.toString() ?: "empty" }
        check(label == "empty")

        // The constructor requires all four fields. Only the result can be null.
        val first: Payload? = storageGetIfPresent(storage, build = ::Payload)
        check(first == null)

        var calls = 0
        fun read(): Payload? = storageGetIfPresent(storage) { id, seq, value, flag ->
            calls++
            Payload(id, seq, value, flag)
        }
        check(read() == null && calls == 0)
        val zero = Payload(0L, 0, 0.0, false)
        storagePutSlice(storage, listOf(zero))
        check(read() == zero && calls == 1)

        val next = Payload(42L, 7, 1.5, true)
        storagePutSlice(storage, listOf(next))
        check(read() == next && calls == 2)
        check(storageGetIfPresent(storage, build = ::Payload) == next)
    }
}

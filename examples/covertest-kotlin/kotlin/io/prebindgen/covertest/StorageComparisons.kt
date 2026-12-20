package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.analytics.storageExpectSummary
import io.prebindgen.covertest.analytics.storageMatchesSummary
import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.storageGetVec
import io.prebindgen.covertest.collections.storagePutSlice
import io.prebindgen.covertest.storage.storageNew

internal fun checkStorageComparisons() {
    val rows = listOf(Payload(1, 0, 10.0, false), Payload(2, 0, 30.0, true))
    // Integer literals alone would also compile against the generated Long overload.
    val count: Int = rows.size
    val wide: Long = count.toLong()
    val fail = JniErrorHandler<Boolean> { error("unexpected comparison error: $it") }
    val storage = storageNew()
    storage.use {
        storagePutSlice(storage, rows)
        check(storageMatchesSummary(storage, wide, 40.0))
        check(!storageMatchesSummary(storage, wide - 1, 40.0))
        check(storageExpectSummary(storage, wide, 40.0, fail))
        check(!storageExpectSummary(storage, wide, 41.0, fail))
        check(storageExpectSummary(storage, count, 40.0, fail))
        check(!storageExpectSummary(storage, count - 1, 40.0, fail))

        // Selector 0 constructs a Summary. Invalid selectors leave the owner available.
        var invalid = 0
        val rejectSelector = JniErrorHandler<Boolean> {
            check(it == "invalid selector")
            invalid++
            false
        }
        SummaryValue.fromMean(wide, 20.0) { error(it) }.use { expected ->
            check(storageMatchesSummary(storage, 0, wide, 40.0, expected))
            check(storageExpectSummary(storage, 0, wide, 40.0, expected))
            check(!storageMatchesSummary(storage, 2, 0L, 0.0, expected, rejectSelector))
            check(!storageExpectSummary(storage, 2, 0L, 0.0, expected, rejectSelector))
            check(invalid == 2 && !expected.isClosed && expected.total() == 40.0)
            check(storageMatchesSummary(storage, 1, 0L, 0.0, expected))
            check(expected.isClosed)
        }
        SummaryValue.fromMean(wide, 21.0) { error(it) }.use { expected ->
            check(!storageExpectSummary(storage, 1, 0L, 0.0, expected))
            check(expected.isClosed)
        }

        // A mismatch also consumes the handle. A second transfer must fail.
        var rejected = 0
        val rejectClosed = JniErrorHandler<Boolean> {
            check(it == "null or misaligned allocation pointer")
            rejected++
            false
        }
        SummaryValue.fromMean(wide, 21.0) { error(it) }.use { expected ->
            check(!storageMatchesSummary(storage, expected))
            check(expected.isClosed)
            check(!storageMatchesSummary(storage, expected, rejectClosed))
        }
        SummaryValue.fromMean(wide, 20.0) { error(it) }.use { expected ->
            check(storageExpectSummary(storage, expected))
            check(expected.isClosed)
            check(!storageExpectSummary(storage, expected, rejectClosed))
        }
        check(rejected == 2 && storageGetVec(storage) == rows)
        storagePutSlice(storage, rows.take(1))
        check(storageMatchesSummary(storage, 1L, 10.0))
        check(storageExpectSummary(storage, 1L, 10.0))
    }

    // Prove the handwritten Int overload forwards the caller's error handler.
    var forwarded = false
    check(!storageExpectSummary(storage, count, 40.0) { message ->
        check(message == "null or misaligned allocation pointer")
        forwarded = true
        false
    })
    check(forwarded)
    println("Storage comparisons PASS: generated splits, selectors, ownership and handwritten Int overload")
}

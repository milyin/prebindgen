package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.analytics.storageSummary
import io.prebindgen.covertest.analytics.storageSummaryFull
import io.prebindgen.covertest.analytics.summaryClones
import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.storagePutSlice
import io.prebindgen.covertest.storage.storageNew

private fun checkSummaryBatch(rows: List<Payload>, expectedCount: Long, expectedTotal: Double) {
    val before = summaryClones()
    val (raw, full) = storageNew().use { storage ->
        if (rows.isNotEmpty()) storagePutSlice(storage, rows)
        storageSummary(storage) { count, total ->
            check(count == expectedCount && total == expectedTotal)
        }

        val failure = IllegalStateException("reject full summary")
        var rejected: SummaryValue? = null
        val attempt = runCatching {
            storageSummaryFull<Unit>(storage) { _, _, owner ->
                check(!owner.isClosed)
                rejected = owner
                throw failure
            }
        }
        check(attempt.exceptionOrNull() === failure)
        check(checkNotNull(rejected).isClosed)

        val owner = storageSummaryFull(storage) { count, total, handle ->
            check(count == expectedCount && total == expectedTotal)
            handle
        }
        storageSummaryHandle(storage) to owner
    }

    full.use {
        raw.use {
            check(raw.count() == expectedCount && raw.total() == expectedTotal)
            check(raw.scaled(2.0) == expectedTotal * 2.0)
            check(summaryTotalRaw(1, 0L, -1.0, raw) == expectedTotal)
            check(raw.isClosed)
        }
        check(full.count() == expectedCount && full.total() == expectedTotal)
    }
    full.close()
    check(full.isClosed && full.total(onError = { -1.0 }) == -1.0)
    check(summaryClones() == before)
}

internal fun checkSummaryReturns() {
    checkSummaryBatch(emptyList(), 0L, 0.0)
    checkSummaryBatch(listOf(Payload(1, 0, 10.0, false), Payload(2, 0, 30.0, false)), 2L, 40.0)
    println("Summary fields, raw and full owners passed without clones, including rollback and retry")
}

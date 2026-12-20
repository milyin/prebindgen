package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.analytics.storageSummaryProbe
import io.prebindgen.covertest.analytics.summaryClones
import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.storagePutSlice
import io.prebindgen.covertest.storage.storageNew

internal fun checkConditionalSummary() {
    val before = summaryClones()
    val owner = storageNew().use { storage ->
        storageSummaryProbe(storage) { count, total, handle ->
            check(count == 0L && total == 0.0 && handle == null)
        }
        check(summaryClones() == before)

        storagePutSlice(storage, listOf(Payload(1, 0, 10.0, false), Payload(2, 0, 30.0, false)))
        val failure = IllegalStateException("reject summary")
        var rejected: SummaryValue? = null
        val attempt = runCatching {
            storageSummaryProbe<Unit>(storage) { _, _, handle ->
                rejected = checkNotNull(handle)
                throw failure
            }
        }
        check(attempt.exceptionOrNull() === failure)
        check(checkNotNull(rejected).isClosed && summaryClones() == before + 1uL)

        storageSummaryProbe(storage) { count, total, handle ->
            check(count == 2L && total == 40.0)
            checkNotNull(handle)
        }
    }
    owner.use {
        check(summaryClones() == before + 2uL)
        check(it.count() == 2L && it.total() == 40.0 && it.mean() == 20.0)
    }
    owner.close()
    check(owner.isClosed && owner.count(onError = { -1L }) == -1L)
    println("Conditional Summary passed empty, rollback, retry and independent ownership checks")
}

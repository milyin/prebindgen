package io.prebindgen.covertest

import io.prebindgen.covertest.model.Lookup
import io.prebindgen.covertest.model.ledgerEach
import io.prebindgen.covertest.model.ledgerNew
import io.prebindgen.covertest.model.reportEach

private fun Lookup?.checkFound(count: Long, total: Double) {
    check(this is Lookup.Found && !v0.isClosed)
    check(v0.count() == count && v0.total() == total)
}

private fun checkReportEach() {
    val rows = mutableListOf<Slot>()
    try {
        reportEach(3L, { count, total, takenSecs, takenNanos, secs, nanos, outcome, label ->
            rows.add(Slot(true, count, total, takenSecs, takenNanos, secs, nanos, outcome, label))
        })
        // Check outside the callback so a failed assertion reaches the test runner.
        check(rows.size == 3)
        rows.forEachIndexed { index, row ->
            check(row.label == "r$index" && row.count == (index - 1L).coerceAtLeast(0L))
            check(row.total == 10.0 * index && row.secs == 1L && row.nanos == 2L)
            row.checkStamp(index != 1)
        }
        check(rows[0].outcome == Lookup.Failed("negative count"))
        check(rows[1].outcome === Lookup.Absent)
        rows[2].outcome.checkFound(1L, 20.0)
    } finally {
        rows.forEach { it.outcome?.close() }
    }
    rows[2].checkClosed()
}

private class Slot(
    val present: Boolean, val count: Long?, val total: Double?,
    val takenSecs: Long?, val takenNanos: Long?, val secs: Long?, val nanos: Long?,
    val outcome: Lookup?, val label: String?,
) {
    fun checkStamp(taken: Boolean) {
        if (taken) check(takenSecs == 7L && takenNanos == 8L)
        else check(takenSecs == null && takenNanos == null)
    }

    fun verify(seed: Long?) {
        check(present == (seed != null))
        if (seed == null) {
            check(count == null && total == null && takenSecs == null && takenNanos == null)
            check(secs == null && nanos == null && outcome == null && label == null)
            return
        }
        check(label == "l$seed" && count == seed && total == 10.0 * seed)
        check(secs == 1L && nanos == 2L)
        checkStamp(seed == 2L)
        outcome.checkFound(seed, 10.0 * seed)
    }

    fun checkClosed() {
        if (outcome is Lookup.Found) check(outcome.v0.isClosed)
    }
}

private class LedgerRow(val filed: Slot, val archived: Slot) {
    fun verify(n: Int) {
        filed.verify(if (n and 1 != 0) 1L else null)
        archived.verify(if (n and 2 != 0) 2L else null)
    }

    fun checkClosed() {
        filed.checkClosed()
        archived.checkClosed()
    }
}

private fun buildLedger(n: Int, build: (LedgerRow) -> LedgerRow) =
    ledgerNew(n.toLong()) {
        filed, fCount, fTotal, fTs, fTn, fSecs, fNanos, fOutcome, fLabel,
        archived, aCount, aTotal, aTs, aTn, aSecs, aNanos, aOutcome, aLabel ->
        build(LedgerRow(
            Slot(filed, fCount, fTotal, fTs, fTn, fSecs, fNanos, fOutcome, fLabel),
            Slot(archived, aCount, aTotal, aTs, aTn, aSecs, aNanos, aOutcome, aLabel),
        ))
    }

private fun checkLedgerNew() {
    val failure = IllegalStateException("reject ledger")
    var rejected: LedgerRow? = null
    val caught = runCatching {
        buildLedger(3) { row ->
            row.verify(3)
            rejected = row
            throw failure
        }
    }.exceptionOrNull()
    check(caught === failure)
    checkNotNull(rejected).checkClosed()

    for (n in 0..3) {
        val row = buildLedger(n) { it }
        row.filed.outcome.use {
            row.archived.outcome.use { row.verify(n) }
        }
        row.checkClosed()
    }
}

private fun checkLedgerEach() {
    val rows = mutableListOf<LedgerRow>()
    ledgerEach(8L, {
        filed, fCount, fTotal, fTs, fTn, fSecs, fNanos, fOutcome, fLabel,
        archived, aCount, aTotal, aTs, aTn, aSecs, aNanos, aOutcome, aLabel ->
        // The 0.5.1 proxy closed these. Both outcomes now transfer to us,
        // even when we throw. Enter both scopes before reading either one.
        fOutcome.use {
            aOutcome.use {
                val row = LedgerRow(
                    Slot(filed, fCount, fTotal, fTs, fTn, fSecs, fNanos, fOutcome, fLabel),
                    Slot(archived, aCount, aTotal, aTs, aTn, aSecs, aNanos, aOutcome, aLabel),
                )
                row.verify(rows.size)
                rows.add(row)
                if (rows.size == 4) error("expected Ledger callback failure")
            }
        }
    })
    // Void callbacks report and clear exceptions. Require another full cycle.
    check(rows.size == 8)
    rows.forEach { it.checkClosed() }
}

fun checkReports() {
    checkReportEach()
    checkLedgerNew()
    checkLedgerEach()
}

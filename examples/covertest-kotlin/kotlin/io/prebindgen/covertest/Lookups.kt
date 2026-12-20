package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.model.Lookup
import io.prebindgen.covertest.model.dossierNew
import io.prebindgen.covertest.model.lookupEach
import io.prebindgen.covertest.model.lookupOf
import io.prebindgen.covertest.model.verdictNew

private fun SummaryValue.checkValues(count: Long, total: Double) {
    check(!isClosed && count() == count && total() == total)
}

private fun checkLookupEach() {
    val delivered = mutableListOf<Lookup>()
    val values = mutableListOf<Pair<Long, Double>>()
    val closedBeforeNext = mutableListOf<Boolean>()
    var taken: SummaryValue? = null
    lookupEach(5L, 2.5, { outcome ->
        val previous = delivered.lastOrNull()
        if (previous is Lookup.Found) closedBeforeNext.add(previous.v0.isClosed)
        delivered.add(outcome)
        if (outcome is Lookup.Found) {
            val summary = outcome.v0
            val count = summary.count()
            values.add(count to summary.total())
            when (count) {
                1L -> error("expected Lookup callback failure")
                2L -> Unit // Return normally with only a plain reference.
                3L -> taken = summary.take()
            }
        }
    })

    // JNI reports and clears callback exceptions. Assert the complete sequence here.
    val owner = checkNotNull(taken)
    owner.use {
        check(delivered.size == 5)
        check(delivered[0] == Lookup.Failed("negative count"))
        check(delivered[1] === Lookup.Absent)
        check(values == listOf(1L to 2.5, 2L to 2.5, 3L to 2.5))
        check(closedBeforeNext == listOf(true, true)) // Throw, then normal return.
        check((delivered.last() as Lookup.Found).v0.isClosed)
        it.checkValues(3L, 2.5)
    }
    check(owner.isClosed)
}

private fun checkLookupRecords() {
    // The 0.5.1 records cascaded close(). Now close the shared owner directly.
    val verdict = verdictNew(7L, 3L, 1.5)
    val copy = verdict.outcome.use { outcome ->
        check(verdict.id == 7L && outcome is Lookup.Found)
        outcome.v0.checkValues(3L, 1.5)
        verdict.copy()
    }
    check(copy.outcome === verdict.outcome)
    check((copy.outcome as Lookup.Found).v0.isClosed)

    val absent = verdictNew(8L, 0L, 0.0)
    absent.outcome.use { check(absent.id == 8L && it === Lookup.Absent) }
    val failed = verdictNew(9L, -1L, 0.0)
    failed.outcome.use { check(failed.id == 9L && it == Lookup.Failed("negative count")) }

    val dossier = dossierNew(5L, 3L, 4L, 2.0)
    val dossierCopy = dossier.holder.summary.use {
        check(dossier.note == 5L && dossier.holder.tag == 3L)
        it.checkValues(4L, 2.0)
        dossier.copy()
    }
    check(dossierCopy.holder === dossier.holder)
    check(dossierCopy.holder.summary.isClosed)
}

fun checkLookups() {
    lookupOf(-1L, 0.0).use { check(it == Lookup.Failed("negative count")) }
    lookupOf(0L, 0.0).use { check(it === Lookup.Absent) }
    val found = lookupOf(3L, 7.5)
    found.use {
        check(it is Lookup.Found)
        it.v0.checkValues(3L, 7.5)
    }
    check((found as Lookup.Found).v0.isClosed)
    checkLookupEach()
    checkLookupRecords()
}

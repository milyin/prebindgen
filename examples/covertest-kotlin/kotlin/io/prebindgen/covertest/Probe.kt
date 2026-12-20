package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.model.Lookup
import io.prebindgen.covertest.model.probeEach
import io.prebindgen.covertest.model.probeNew

// The builder now receives the same Lookup? as the callback. Where 0.5.1
// inspected a nullable tag, match null and the live tag-zero object directly.
private fun checkOutcome(count: Long, outcome: Lookup?) {
    when (count) {
        -2L -> check(outcome == null)
        -1L -> check(outcome == Lookup.Failed("negative count"))
        0L -> check(outcome === Lookup.Absent)
        1L -> {
            check(outcome is Lookup.Found)
            check(!outcome.v0.isClosed)
            check(outcome.v0.count() == 1L && outcome.v0.total() == 5.0)
        }
        else -> error("unexpected probe count $count")
    }
}

fun checkProbe() {
    // The callback transfers ownership. Read the Summary only after returning
    // from native code, then close it through the enclosing Lookup.
    val rows = mutableListOf<Pair<Long, Lookup?>>()
    try {
        probeEach(4L, 5.0, { seq, outcome -> rows.add(seq to outcome) })
        check(rows.size == 4)
        rows.forEachIndexed { index, (seq, outcome) ->
            check(seq == index.toLong())
            checkOutcome(index - 2L, outcome)
        }
    } finally {
        rows.forEach { (_, outcome) -> outcome?.close() }
    }
    check((rows.last().second as Lookup.Found).v0.isClosed)

    val failure = IllegalStateException("reject probe")
    var rejected: SummaryValue? = null
    val caught = runCatching {
        probeNew<Unit>(9L, 1L, 5.0) { _, outcome ->
            check(outcome is Lookup.Found && !outcome.v0.isClosed)
            rejected = outcome.v0
            throw failure
        }
    }.exceptionOrNull()
    check(caught === failure)
    check(checkNotNull(rejected).isClosed)

    // Reuse the builder path after rollback, with a sequence unrelated to count.
    for (count in -2L..1L) {
        val (seq, outcome) = probeNew(9L, count, 5.0) { seq, outcome -> seq to outcome }
        outcome.use {
            check(seq == 9L)
            checkOutcome(count, it)
        }
        if (outcome is Lookup.Found) check(outcome.v0.isClosed)
    }
}

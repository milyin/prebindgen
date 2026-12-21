package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.analytics.describeSummary
import io.prebindgen.covertest.bulk.bulkDrops
import io.prebindgen.covertest.esc_pkg.Esc_Probe
import io.prebindgen.covertest.members.model.Key
import io.prebindgen.covertest.members.model.Row
import io.prebindgen.covertest.members.model.RowApi
import io.prebindgen.covertest.members.model.asStr
import io.prebindgen.covertest.members.model.rowNew

private fun checkLocalSummaryFunctions() {
    val summary = SummaryValue.fromMean(4L, 2.5) { error(it) }
    summary.use {
        check(summary.count() == 4L && summary.total() == 10.0)
        check(summary.mean() == 2.5)
        val recovered = SummaryValue.fromMean(-1L, 2.5) { message ->
            check(message == "summary count must be non-negative, got -1")
            summary
        }
        check(recovered === summary)
        SummaryValue.fromMean(0L, 2.5) { error(it) }.use { empty ->
            check(empty.count() == 0L && empty.mean() == 0.0)
        }
        check(describeSummary(0, 2L, 8.0, null, false) == "2/8")
        check(describeSummary(1, 0L, 0.0, summary, true) == "summary of 4 payloads totalling 10")
        check(!summary.isClosed && summary.mean() == 2.5)
    }
    check(summary.isClosed)
    check(summary.mean(onError = { -1.0 }) == -1.0)
}

private fun checkJniPackageEscaping() {
    val drops = bulkDrops()
    val probe = Esc_Probe.escapeProbeNew(7L)
    check(!probe.isClosed)
    check(probe.escapeProbeValue() == 7L)
    probe.close()
    check(probe.isClosed && bulkDrops() == drops + 1uL)
    probe.close()
    check(bulkDrops() == drops + 1uL)
    check(runCatching { probe.escapeProbeValue() }.exceptionOrNull() is IllegalArgumentException)
}

internal fun checkMembers() {
    checkInterfaces()
    checkJniPackageEscaping()
    checkLocalSummaryFunctions()
    val key = Key.newKey("borrowed")
    key.use {
        check(key.asStr() == "borrowed")
        check(asStr(key) == "borrowed")
        key.append("!")
        check(key.asStr() == "borrowed!")
        check(key.consume() == 9UL)
        check(key.isClosed)
        check(key.asStr(onError = { "closed" }) == "closed")
    }

    val row = Row.fromText("41", byteArrayOf(1, 2))
    val view: RowApi = row
    check(view.io == 41L && view.tag === row.tag)
    check(view.offset(1) == 42L)
    check(row.offset(-1) == 40L)
    check(row == rowNew(41L, byteArrayOf(1, 2)))
    println("Kotlin instance methods and companion factories passed")
}

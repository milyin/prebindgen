package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.PayloadApi
import io.prebindgen.covertest.enums.Priority
import io.prebindgen.covertest.enums.PriorityKind
import io.prebindgen.covertest.model.Lookup
import io.prebindgen.covertest.model.LookupApi
import io.prebindgen.covertest.storage.storageNew

interface CovResource : StorageApi {
    val live: Boolean get() = !isClosed
    fun isEmpty(): Boolean = len() == 0L
    fun totals(): Pair<Long, Double> = summary { count, total -> count to total }
}

interface Timestamped : PayloadApi {
    val fresh: Boolean get() = seq > 0
}

interface Ranked : PriorityKind {
    fun outranks(other: PriorityKind): Boolean = wireValue > other.wireValue
}

internal fun checkInterfaces() {
    val storage = storageNew()
    val resource: CovResource = storage
    resource.use {
        check(it.live && it.isEmpty() && it.len() == 0L)
        storagePutByTake(storage, 7L, 0, 3.5, false)
        check(!it.isEmpty() && it.len() == 1L)
        check(it.totals() == (1L to 3.5) && it.matches(1L, 3.5))
        SummaryValue.fromMean(1L, 3.5) { error(it) }.use { expected ->
            check(resource.matches(expected))
            check(expected.isClosed && resource.live)
        }
    }
    check(!resource.live && storage.isClosed)
    check(resource.len(onError = { -1L }) == -1L)

    val owner: StorageApi = storageNew()
    owner.take().use { check(owner.isClosed && !it.isClosed && it.len() == 0L) }
    val fresh: Timestamped = Payload(1L, 5, 0.0, false)
    val stale: Timestamped = Payload(1L, 0, 0.0, false)
    check(fresh.seq == 5 && fresh.fresh && !stale.fresh)
    val high: Ranked = Priority.High
    check(high.outranks(Priority.Low) && !Priority.Low.outranks(high))
    val absent: LookupApi = Lookup.Absent
    absent.close()
    println("Kotlin SDK interfaces passed")
}

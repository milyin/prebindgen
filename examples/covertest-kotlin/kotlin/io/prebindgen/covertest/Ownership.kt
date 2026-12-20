package io.prebindgen.covertest

import io.prebindgen.covertest.storage.storageNew
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicReference

private fun rejected(action: () -> Unit) {
    try { action() } catch (_: IllegalArgumentException) { return }
    error("expected input rejection")
}

private fun checkLiveStorageWrites() {
    val a = storageWithPayload(41, 0, 0.0, false)
    val b = storageWithPayload(42, 0, 0.0, false)
    val c = storageNew()
    val iterations = 2_000
    val start = CountDownLatch(4)
    val failure = AtomicReference<Throwable?>()
    fun worker(body: (Int) -> Unit) = Thread {
        try {
            start.countDown()
            start.await()
            repeat(iterations, body)
        } catch (e: Throwable) {
            failure.compareAndSet(null, e)
        }
    }.apply { isDaemon = true }

    val workers = listOf(
        worker { storagePutByTake(c, it + 1L, 0, 0.0, false) },
        worker { check(storageTotalLen(a, b, c) in 2L..3L) },
        worker { check(storageTotalLen(c, b, a) in 2L..3L) },
        worker {
            // All three borrows must see the same batch, including on the first put.
            val total = storageTotalLen(c, c, c)
            check(total == 0L || total == 3L) { "inconsistent repeated Storage length: $total" }
        },
    )
    try {
        // Check both endpoints even if the writer runs before every reader.
        check(storageTotalLen(a, b, c) == 2L && storageTotalLen(c, b, a) == 2L)
        check(storageTotalLen(c, c, c) == 0L)
        workers.forEach { it.start() }
        workers.forEach { it.join(10_000) }
        check(workers.none { it.isAlive }) { "live Storage read/write deadlock" }
        failure.get()?.let { throw it }

        check(storageLen(c) == 1L && storageContains(c, iterations.toLong()))
        check(storageContains(a, 41) && storageContains(b, 42))
        check(storageTotalLen(a, b, c) == 3L && storageTotalLen(c, b, a) == 3L)
        check(storageTotalLen(c, c, c) == 3L)
    } finally {
        // Closing also takes the monitors, so never block cleanup on a deadlocked worker.
        if (workers.none { it.isAlive }) {
            a.close(); b.close(); c.close()
        }
    }
}

fun checkOwnership() {
    checkLiveStorageWrites()
    val invalidReport = reportNew(1, 2.0, "original") { _, _, _, _, handle -> handle }
    rejectNullPrecondition { reportRelabel(invalidReport, invalidJavaNull()) { _, _, _, _, handle -> handle.close() } }
    check(!invalidReport.isClosed)
    invalidReport.close()
    val report = reportNew(1, 2.0, "original") { _, _, _, _, handle -> handle }
    reportRelabel(report, "changed") { _, _, _, label, handle ->
        check(label == "changed" && report.isClosed)
        handle.close()
    }
    report.close()
    val a = storageWithPayload(42, 1, 2.5, false)
    val b = storageWithPayload(7, 2, 4.0, true)
    val c = storageNew()
    check(storageLen(a) == 1L && storageContains(a, 42))
    storagePutByTake(c, 9, 3, 1.5, false)
    check(storageContains(c, 9) && !c.isClosed)
    // Repeated shared borrows are legal. All monitors use one ordering.
    check(storageTotalLen(a, a, a) == 3L)
    // Nine fixed accesses exercise a stack hash table and optional inactive storage.
    val target = storageWithPayload(0, 0, 0.0, false)
    check(storageAccumulateLengths(target, a, a, a, a, a, a, a, null) == 7L)
    check(storageAccumulateLengths(target, a, a, a, a, a, a, a, a) == 15L)
    rejected { storageAccumulateLengths(target, target, a, a, a, a, a, a, null) }
    rejected { storageAccumulateLengths(target, a, a, a, a, a, a, a, target) }
    check(storageContains(target, 15))
    target.close()

    val failure = AtomicReference<Throwable?>()
    val start = CountDownLatch(1)
    val readers = listOf(listOf(a, b, c), listOf(c, b, a)).map { order ->
        Thread {
            try {
                start.await()
                repeat(2000) { check(storageTotalLen(order[0], order[1], order[2]) == 3L) }
            } catch (e: Throwable) { failure.set(e) }
        }.also { it.isDaemon = true; it.start() }
    }
    start.countDown()
    readers.forEach { it.join(10000); check(!it.isAlive) { "handle lock deadlock" } }
    failure.get()?.let { throw it }

    val invalidNested = storageSummaryHandle(a)
    rejectNullPrecondition { reportLabel(1, 0, 0.0, invalidNested, invalidJavaNull()) }
    check(!invalidNested.isClosed)
    invalidNested.close()
    val nested = storageSummaryHandle(a)
    check(reportLabel(1, 0, 0.0, nested, "nested") == "nested")
    check(nested.isClosed)
    val invalidFirst = storageSummaryHandle(a)
    val second = storageSummaryHandle(b)
    rejected { summaryMerge(1, 0, 0.0, invalidFirst, 2, 0, 0.0, second) { _, _ -> } }
    check(invalidFirst.isClosed && !second.isClosed)
    val alias = storageSummaryHandle(a)
    rejected { summaryMerge(1, 0, 0.0, alias, 1, 0, 0.0, null) { _, _ -> } }
    check(!alias.isClosed) // Kotlin rejects a required null before entering JNI.
    rejected { summaryMerge(1, 0, 0.0, alias, 1, 0, 0.0, alias) { _, _ -> } }
    check(!alias.isClosed) // Kotlin preflight rejects aliases before native ownership transfer.
    alias.close()
    val first = storageSummaryHandle(a)
    summaryMerge(1, 0, 0.0, first, 1, 0, 0.0, second) { count, total ->
        check(count == 2L && total == 6.5)
        check(first.isClosed && second.isClosed)
    }
    first.close(); second.close()

    // A native panic after transfer still marks the selected input consumed.
    val doomed = storageSummaryHandle(a)
    rejected { summaryMerge(1, 0, 0.0, doomed, 0, Long.MAX_VALUE, 0.0, null) { _, _ -> } }
    check(doomed.isClosed)
    doomed.close()

    // close races against a borrow and a consuming call; exactly one can own it.
    repeat(100) {
        val owner = storageSummaryHandle(a)
        val gate = CountDownLatch(1)
        val taker = Thread {
            try {
                gate.await()
                try { summaryTotalRaw(1, 0, 0.0, owner) }
                catch (_: IllegalArgumentException) { }
            } catch (e: Throwable) { failure.set(e) }
        }
        val closer = Thread { gate.await(); owner.close() }
        taker.start(); closer.start(); gate.countDown()
        taker.join(); closer.join()
        check(owner.isClosed)
    }
    failure.get()?.let { throw it }
    val borrowed = storageWithPayload(1, 0, 0.0, false)
    val reader = Thread {
        try { repeat(2000) { try { storageLen(borrowed) } catch (_: IllegalArgumentException) { } } }
        catch (e: Throwable) { failure.set(e) }
    }
    reader.start(); borrowed.close(); reader.join()
    failure.get()?.let { throw it }
    a.close(); b.close(); c.close()
}

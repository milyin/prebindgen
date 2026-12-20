package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.gc.*
import java.lang.ref.WeakReference
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicReference

private fun awaitGcDrops(id: ULong, count: ULong, wrappers: List<WeakReference<out NativeHandle>>) {
    val deadline = System.nanoTime() + 15_000_000_000L
    while ((gcResourceDrops(id) < count || wrappers.any { it.get() != null }) && System.nanoTime() < deadline) {
        System.gc()
        Thread.sleep(10)
    }
    check(gcResourceDrops(id) == count) { "id=$id: expected $count drops, got ${gcResourceDrops(id)}" }
    check(wrappers.all { it.get() == null }) { "Cleaner retained a wrapper" }
}

// Keep wrappers out of the caller's frame while testing actual GC reachability.
private fun abandonedGcResources(): List<WeakReference<GcResource>> {
    val refs = ArrayList<WeakReference<GcResource>>()
    refs.add(WeakReference(gcResourceNew(10uL, 42uL)))
    gcResourceEmitOwned(11uL, 43uL, { refs.add(WeakReference(it)) })
    for (value in gcResourceRows(12uL, 16uL)) refs.add(WeakReference(value))
    return refs
}

private fun settledGcResources(): List<WeakReference<GcResource>> {
    val closed = gcResourceNew(13uL, 1uL)
    closed.close()
    val consumed = gcResourceNew(13uL, 2uL)
    check(gcResourceConsume(consumed) == 2uL)
    val transferred = gcResourceNew(13uL, 3uL)
    val next = transferred.take()
    next.close()
    return listOf(closed, consumed, transferred, next).map { WeakReference(it) }
}

// Each probe moves into one native Summary and drops with it, even when
// summaryTotalRaw consumes the owner in Rust. Unrelated summaries have no probe.
private fun trackedSummary(id: ULong): SummaryValue {
    val summary = SummaryValue.fromMean(4L, 2.5) { error(it) }
    val probe = gcResourceNew(id, 0uL)
    summaryTrackDrop(summary, probe)
    check(probe.isClosed && gcResourceDrops(id) == 0uL)
    check(summary.total() == 10.0)
    return summary
}

private fun checkReleased(summary: SummaryValue) {
    check(summary.isClosed)
    check(summary.total { -1.0 } == -1.0)
    check(runCatching { summary.take() }.exceptionOrNull() is IllegalStateException)
    summary.close()
}

private fun takenSummary(): Pair<WeakReference<SummaryValue>, SummaryValue> {
    val source = trackedSummary(23uL)
    val owner = source.take()
    checkReleased(source)
    check(gcResourceDrops(23uL) == 0uL)
    return WeakReference(source) to owner
}

private fun settledSummaries(): List<WeakReference<SummaryValue>> {
    val closed = trackedSummary(22uL)
    closed.close()
    check(gcResourceDrops(22uL) == 1uL)
    checkReleased(closed)

    val (source, owner) = takenSummary()
    // Collecting the old wrapper must leave the new one usable.
    awaitGcDrops(23uL, 0uL, listOf(source))
    check(!owner.isClosed && owner.total() == 10.0)
    owner.close()
    checkReleased(owner)
    check(gcResourceDrops(23uL) == 1uL)

    val consumed = trackedSummary(24uL)
    check(summaryTotalRaw(1, 0L, 0.0, consumed) == 10.0)
    check(gcResourceDrops(24uL) == 1uL)
    checkReleased(consumed)
    return listOf(closed, owner, consumed).map { WeakReference(it) }
}

private fun abandonedSummary() = WeakReference(trackedSummary(25uL))

private fun checkSummaryCleanup() {
    val settled = settledSummaries()
    awaitGcDrops(25uL, 1uL, settled + abandonedSummary())
    repeat(3) { System.gc(); Thread.sleep(10) }
    for (id in 22uL..25uL) check(gcResourceDrops(id) == 1uL) { "Summary $id released more than once" }
    trackedSummary(26uL).use { check(it.count() == 4L && it.mean() == 2.5) }
    check(gcResourceDrops(26uL) == 1uL)
    println("SummaryValue PASS: close, take, consumption and abandoned cleanup each released one owner")
}

private fun temporaryBorrowedRows(): ULong =
    gcResourceReadRows(List(256) { gcResourceNew(20uL, it.toULong()) })

private fun checkPlainHandles() {
    val old = plainResourceNew(27uL, 42uL)
    val owner = old.take()
    old.close()
    check(old.isClosed && gcResourceDrops(27uL) == 0uL)
    var errors = 0
    val stale = JniErrorHandler<ULong> { check(!it.isNullOrEmpty()); errors++; 0uL }
    check(plainResourceValue(old, stale) == 0uL)

    // Validation fails before transfer. Recovery may reenter the same capture
    // pool and return a live owner. The outer call must not wrap or drop zero.
    val recovered = plainResourceKeep(owner, owner) {
        check(it == "conflicting input aliases")
        plainResourceNew(28uL, 43uL)
    }
    check(plainResourceValue(owner) == 42uL && plainResourceValue(recovered) == 43uL)
    val expected = IllegalStateException("handler failure")
    val failure = runCatching { plainResourceKeep(owner, owner) { throw expected } }
    check(failure.exceptionOrNull() === expected)
    check(gcResourceDrops(27uL) == 0uL && gcResourceDrops(28uL) == 0uL)

    val next = plainResourceKeep(owner, recovered)
    check(owner.isClosed && recovered.isClosed && !next.isClosed)
    owner.close()
    recovered.close()
    check(gcResourceDrops(27uL) == 0uL && gcResourceDrops(28uL) == 1uL)
    check(plainResourceValue(owner, stale) == 0uL && plainResourceValue(next) == 42uL)
    next.close()
    next.close()
    check(plainResourceValue(next, stale) == 0uL && errors == 3)
    check(runCatching { next.take() }.exceptionOrNull() is IllegalStateException)
    check(gcResourceDrops(27uL) == 1uL)

    val racing = plainResourceNew(29uL, 44uL)
    val start = CountDownLatch(1)
    val workers = List(8) {
        java.util.concurrent.FutureTask {
            start.await()
            repeat(100) {
                val value = plainResourceValue(racing) { 0uL }
                check(value == 44uL || value == 0uL)
                racing.close()
            }
        }.also { Thread(it).start() }
    }
    start.countDown()
    workers.forEach { it.get() }
    check(racing.isClosed && gcResourceDrops(29uL) == 1uL)
}

// A read racing a transfer or close sees the live value or a routed error.
// A nested read and a throwing handler must both run after unlocking.
private fun <T : NativeHandle> checkScalarReads(
    id: ULong, source: T, take: (T) -> T, read: (T, JniErrorHandler<ULong>) -> ULong
) {
    val fail = JniErrorHandler<Nothing> { error(it ?: "unexpected binding failure") }
    val expected = ULong.MAX_VALUE
    fun race(owner: T, change: () -> Unit) {
        val start = CountDownLatch(1)
        val reader = java.util.concurrent.FutureTask {
            val stale = JniErrorHandler<ULong> {
                check(!it.isNullOrEmpty() && !Thread.holdsLock(owner))
                0uL
            }
            check(read(owner, fail) == expected)
            start.countDown()
            repeat(100) {
                val value = read(owner, stale)
                check(value == expected || value == 0uL)
            }
        }
        Thread(reader).start()
        check(start.await(10, java.util.concurrent.TimeUnit.SECONDS))
        change()
        reader.get()
        check(owner.isClosed)
    }

    var moved: T? = null
    race(source) { moved = take(source) }
    val live = checkNotNull(moved)
    check(read(source, JniErrorHandler {
        check(!Thread.holdsLock(source) && !it.isNullOrEmpty())
        read(source, JniErrorHandler { read(live, fail) })
    }) == expected)
    val failure = IllegalStateException("read handler")
    val thrown = runCatching { read(source, JniErrorHandler { throw failure }) }
    check(thrown.exceptionOrNull() === failure)
    source.close()
    check(gcResourceDrops(id) == 0uL && read(live, fail) == expected)
    race(live) { live.close() }
    check(read(live, JniErrorHandler { 0uL }) == 0uL && gcResourceDrops(id) == 1uL)
}

fun checkGcHandles() {
    checkScalarReads(30uL, plainResourceNew(30uL, ULong.MAX_VALUE), PlainResource::take, ::plainResourceValue)
    checkScalarReads(31uL, gcResourceNew(31uL, ULong.MAX_VALUE), GcResource::take, ::gcResourceValue)
    checkPlainHandles()
    val a = gcResourceNew(id = 0uL, value = 42uL)
    check(gcResourceValue(value = a) == 42uL)
    a.close()
    a.close()
    check(a.isClosed && gcResourceDrops(0uL) == 1uL)
    try { a.take(); error("closed take accepted") } catch (_: IllegalStateException) { }

    val old = gcResourceNew(1uL, 43uL)
    val owner = old.take()
    check(old.isClosed && !owner.isClosed && gcResourceDrops(1uL) == 0uL)
    old.close()
    check(gcResourceValue(owner) == 43uL)
    owner.close()
    check(gcResourceDrops(1uL) == 1uL)

    val consumed = gcResourceNew(2uL, 44uL)
    check(gcResourceConsume(consumed) == 44uL)
    check(consumed.isClosed && gcResourceDrops(2uL) == 1uL)
    consumed.close()

    val failure = gcResourceNew(3uL, 45uL)
    check(gcResourceFail(failure, { error(it ?: "binding error") }) { it.toULong() } == 17uL)
    check(failure.isClosed && gcResourceDrops(3uL) == 1uL)
    failure.close()

    val errorOwner = gcResourceNew(14uL, 45uL)
    val handlerFailure = IllegalStateException("expected domain handler failure")
    try {
        gcResourceFail(errorOwner, { error(it ?: "binding error") }) { throw handlerFailure }
        error("handler failure missing")
    } catch (caught: IllegalStateException) { check(caught === handlerFailure) }
    check(errorOwner.isClosed && gcResourceDrops(14uL) == 1uL)
    errorOwner.close()

    val duplicate = gcResourceNew(4uL, 46uL)
    try { gcResourcePair(duplicate, duplicate); error("duplicate move accepted") }
    catch (_: IllegalArgumentException) { }
    // Preflight rejects duplicate moves before native code consumes either one.
    check(!duplicate.isClosed && gcResourceDrops(4uL) == 0uL)
    duplicate.close()
    check(gcResourceDrops(4uL) == 1uL)

    val shared = gcResourceNew(15uL, 4uL)
    check(gcResourceThree(shared, shared, shared) == 12uL)
    shared.close()
    val inputs = gcResourceRows(16uL, 4uL)
    check(gcResourceConsumeRows(inputs) == 6uL)
    check(inputs.all { it.isClosed } && gcResourceDrops(16uL) == 4uL)
    inputs.forEach { it.close() }
    check(temporaryBorrowedRows() == 32640uL)
    awaitGcDrops(20uL, 256uL, emptyList())

    // Previously accepted rows stay caller-owned on fold failure. The current
    // and unread suffix are reclaimed, disarming every constructed wrapper.
    var firstRow: GcResource? = null
    val foldFailure = IllegalStateException("expected fold failure")
    try {
        gcResourceRowsFold(17uL, 4uL, 0) { index, row ->
            if (index == 0) { firstRow = row; 1 } else throw foldFailure
        }
        error("fold failure missing")
    } catch (caught: IllegalStateException) { check(caught === foldFailure) }
    check(gcResourceDrops(17uL) == 3uL)
    check(gcResourceValue(checkNotNull(firstRow)) == 0uL)
    firstRow!!.close()
    check(gcResourceDrops(17uL) == 4uL)

    // Simulate allocation failure while registering a constructed collection
    // owner. The raw native field must remain the only owner after own() fails.
    val unregistered = gcResourceNew(18uL, 50uL)
    val nativeField = unregistered.raw
    val journal = CollectionOwners()
    val registrationFailure = OutOfMemoryError("expected owner registration failure")
    val ownersField = CollectionOwners::class.java.getDeclaredField("owners")
    ownersField.isAccessible = true
    ownersField.set(journal, object : ArrayList<NativeHandle>() {
        override fun add(element: NativeHandle): Boolean { throw registrationFailure }
    })
    try { journal.own(unregistered); error("registration failure missing") }
    catch (caught: OutOfMemoryError) { check(caught === registrationFailure) }
    check(unregistered.isClosed && gcResourceDrops(18uL) == 0uL)
    GcResource(nativeField).close()
    check(gcResourceDrops(18uL) == 1uL)

    var delivered: GcResource? = null
    gcResourceEmit(5uL, 47uL, { delivered = it.take() })
    check(gcResourceValue(checkNotNull(delivered)) == 47uL)
    delivered!!.close()
    check(gcResourceDrops(5uL) == 1uL)
    var returned: GcResource? = null
    check(gcResourceReturn({ gcResourceNew(21uL, 51uL).also { returned = it } }) == 51uL)
    check(checkNotNull(returned).isClosed && gcResourceDrops(21uL) == 1uL)
    returned!!.close()

    // The source wrapper is only a temporary; it must stay alive across JNI,
    // including a callback that triggers GC before Rust reads the borrow again.
    val callbackFailure = AtomicReference<Throwable?>()
    val warm = gcResourceNew(19uL, 48uL)
    repeat(10_000) { check(gcResourceHold(warm, {}) == 48uL) }
    warm.close()
    check(gcResourceHold(gcResourceNew(6uL, 48uL), {
        try {
            repeat(3) { System.gc(); Thread.sleep(10) }
            check(gcResourceDrops(6uL) == 0uL)
        } catch (failure: Throwable) { callbackFailure.set(failure) }
    }) == 48uL)
    callbackFailure.get()?.let { throw it }

    val racing = gcResourceNew(7uL, 49uL)
    val start = CountDownLatch(1)
    val threads = List(8) { Thread { start.await(); repeat(100) { racing.close() } }.also { it.start() } }
    start.countDown()
    threads.forEach { it.join() }
    check(racing.isClosed && gcResourceDrops(7uL) == 1uL)

    // A separate action never captures the handle, and even concurrent attempts
    // at executing that action claim its pointer exactly once.
    val releases = AtomicInteger()
    val action = NativeCleaner.Release(2L) { check(it == 2L); releases.incrementAndGet() }
    val cleaners = List(8) { Thread { repeat(100) { action.run() } }.also { it.start() } }
    cleaners.forEach { it.join() }
    check(releases.get() == 1)
    val disarmed = NativeCleaner.Release(2L) { error("consumed pointer released") }
    disarmed.disarm()
    disarmed.run()
    for (raw in listOf(0L, 1L, 3L)) NativeCleaner.Release(raw) { error("closed pointer released") }.run()

    val abandoned = abandonedGcResources()
    awaitGcDrops(10uL, 1uL, abandoned.take(1))
    awaitGcDrops(11uL, 1uL, abandoned.drop(1).take(1))
    awaitGcDrops(12uL, 16uL, abandoned.drop(2))
    awaitGcDrops(13uL, 3uL, settledGcResources())
    repeat(3) { System.gc(); Thread.sleep(10) }
    check(gcResourceDrops(13uL) == 3uL)
    checkSummaryCleanup()
    println("gc-managed PASS: close, take, consumption, failures, callbacks, collections, in-flight borrow and abandoned cleanup")
}

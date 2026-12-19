package io.prebindgen.covertest

import io.prebindgen.covertest.collections.*
import io.prebindgen.covertest.resources.*
import io.prebindgen.covertest.typedrows.*
import io.prebindgen.covertest.callbacks.*

private fun checkBorrowedRowSums(values: LongArray) {
    val leaves = values.iterator()
    fun leaf() = RowLeaf(leaves.nextLong())
    fun row2() = Row2(leaf(), leaf())
    fun row4() = Row4(row2(), row2())
    fun row8() = Row8(row4(), row4())
    fun row16() = Row16(row8(), row8())
    fun row32() = Row32(row16(), row16())
    fun row64() = Row64(row32(), row32())

    val row = Row127(row64(), row32(), row16(), row8(), row4(), row2(), leaf())
    check(row64Sum(row.a) == values.take(64).sum())
    check(row127Sum(row) == values.sum())
}

fun checkTypedSequenceRows() {
    // Zero/shared empty arrays, growth boundaries, reentry and concurrent calls.
    for (size in listOf(0, 1, 2, 3, 7, 8, 9, 10, 11, 63, 64, 65, 1025)) {
        val values = List(size) { 1000000L + it }
        check(collectionI64Fold(values, 0L) { sum, value -> sum + value } == values.sum())
    }
    var nestedCalls = 0
    check(collectionI64Fold(listOf(1001L, 1002L, 1003L), 0L) { sum, value ->
        nestedCalls++
        check(collectionI64Fold(listOf(value, -value), 7L) { a, b -> a + b } == 7L)
        sum + value
    } == 3006L && nestedCalls == 3)
    val failures = java.util.concurrent.ConcurrentLinkedQueue<Throwable>()
    val threads = List(2) { thread -> Thread {
        try {
            repeat(20) {
                val values = List(129) { 1000000L * (thread + 1) + it }
                check(collectionI64Fold(values, 0L) { a, b -> a + b } == values.sum())
            }
        } catch (failure: Throwable) { failures.add(failure) }
    } }
    threads.forEach { it.start() }; threads.forEach { it.join() }
    check(failures.isEmpty()) { failures.toString() }

    // Constructor/fold failure after growth must release the failing and unread
    // owners, preserve accepted owners and keep the original exception.
    val before = ownedResourceDrops()
    val inputs = List(65) { collectionResourceNew(1000000L + it) }
    val retained = mutableListOf<OwnedResource>()
    val original = IllegalStateException("typed row fold failure")
    var calls = 0
    try {
        collectionHandlesFold(inputs, 65, 0, Unit, onError = ResultFailureHandler { error("unexpected source error $it") }) { _, value ->
            check(inputs.all { it.isClosed })
            if (++calls == 33) throw original
            retained.add(value)
        }
        error("fold should throw")
    } catch (failure: IllegalStateException) { check(failure === original) }
    check(retained.size == 32 && retained.none { it.isClosed })
    check(ownedResourceDrops() == before + 33uL)
    retained.forEach { it.close() }
    check(ownedResourceDrops() == before + 65uL)

    // The static native call takes 127 Longs (254 slots) plus one return capture.
    checkBorrowedRowSums(LongArray(127) { 1L })
    checkBorrowedRowSums(LongArray(127) { (1L shl 32) + it })
    // Isolate each leaf so omissions and duplicates cannot cancel in the sum.
    repeat(127) { index ->
        checkBorrowedRowSums(LongArray(127).also { it[index] = 1L })
    }

    // 127 Longs use all 254 constructor parameter slots. The wider row uses
    // legacy arrays; a typed enclosing row must still decode those children.
    check(typedRowsLimit().single().g.value == 1000000L)
    for (size in listOf(0, 1, 3)) {
        val beforeWide = callbackRowResourceDrops()
        val rows = typedRowsWide(size.toULong())
        check(rows.size == size)
        rows.forEachIndexed { index, row ->
            check(row.left.left.left.left.left.left.left.value == 1000000L)
            check(row.right.right.right.right.right.right.right.value == 1000000L)
            check(callbackRowResourceId(row.owner) == index.toLong())
            row.owner.close()
        }
        check(callbackRowResourceDrops() == beforeWide + size && callbackRowResourceLive() == 0L)
    }
    val mixed = typedRowsMixed()
    check(mixed.map { it.size } == listOf(2, 0, 1))
    mixed.flatten().forEach { it.owner.close() }
    check(callbackRowResourceLive() == 0L)

    val workerCalls = java.util.concurrent.atomic.AtomicInteger()
    // The explicit whole-collection projection transfers rows to this callback.
    callbackJobJoin(typedRowsWorker({ rows ->
        try {
            try {
                check(rows.size == 2 && callbackRowResourceId(rows[1].second) == 12L)
                workerCalls.incrementAndGet()
            } finally { rows.forEach { it.first.close(); it.second.close() } }
        } catch (failure: Throwable) { failures.add(failure) }
    }))
    check(workerCalls.get() == 200 && callbackRowResourceLive() == 0L)
    check(failures.isEmpty()) { failures.toString() }

    println("typed sequence capture PASS: growth boundaries, reentry, concurrency and ownership")
}

package io.prebindgen.covertest

import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.analytics.archiveLatest
import io.prebindgen.covertest.analytics.archiveNew
import io.prebindgen.covertest.analytics.archiveStore
import io.prebindgen.covertest.inputcontracts.durationMillis
import io.prebindgen.covertest.model.holderTagOr
import java.time.Duration
import io.prebindgen.covertest.scopedinputs.*

fun checkInputContracts() {
    checkScopedInputs()
    checkBorrowedSelector()
    checkFallibleSelector()
    checkSummaryHelpers()
    checkSelectorProducts()
    checkUnsignedSelectors()
    for (milliseconds in listOf(0L, 1L, -1L, 123456789L, Long.MIN_VALUE, Long.MAX_VALUE)) {
        check(durationMillis(Duration.ofMillis(milliseconds)) == milliseconds)
    }
    check(durationMillis(Duration.ofNanos(1_999_999)) == 1L)
    try {
        durationMillis(Duration.ofSeconds(Long.MAX_VALUE))
        error("expected Duration.toMillis overflow before JNI")
    } catch (_: ArithmeticException) {
        // The custom Kotlin projection keeps java.time.Duration semantics.
    }
}

private fun checkUnsignedSelectors() {
    val max = ULong.MAX_VALUE
    check(scopedUnsignedSelect(-1L) == max)
    check(scopedUnsignedSelect(max) == max)
    check(scopedUnsignedSelect(0, -1L, 0uL) == max)
    check(scopedUnsignedSelect(1, 0L, max) == max)
    check(scopedUnsignedSelectExplicit(0, -1L, 0uL) == max)
    check(scopedUnsignedSelectExplicit(1, 0L, max) == max)

    check(scopedUnsignedSelectOptional(-1L) == max)
    check(scopedUnsignedSelectOptional(max) == max)
    check(scopedUnsignedSelectOptional(null as Long?) == 7uL)
    check(scopedUnsignedSelectOptional(null as ULong?) == 7uL)
    check(scopedUnsignedSelectOptional(true, 1, 0L, max) == max)

    check(scopedUnsignedSelectProduct(2L, 3L) == 23uL)
    check(scopedUnsignedSelectProduct(2L, 3uL) == 23uL)
    check(scopedUnsignedSelectProduct(2uL, 3L) == 23uL)
    check(scopedUnsignedSelectProduct(2uL, 3uL) == 23uL)
    check(scopedUnsignedSelectProduct(0, 2L, 0uL, 1, 0L, 3uL) == 23uL)
    println("unsigned selectors PASS: signed, unsigned, explicit, nullable and mixed products")
}

private fun checkFallibleSelector() {
    val handle = scopedInputNew(30)
    val constructions = fallibleSelectorConstructions()
    val calls = fallibleSelectorCalls()
    val drops = scopedInputDrops()
    val bytes = byteArrayOf(1, 2)
    var bindingErrors = 0
    var domainErrors = 0
    var expectedBindingError: String? = null
    val binding = JniErrorHandler<Long> {
        check(it == expectedBindingError && it != null)
        bindingErrors++
        -1L
    }
    val domain = ResultFailureHandler<Long> {
        check(it == -7L)
        domainErrors++
        -2L
    }
    try {
        check(fallibleSelectorRead("20", bytes, binding, domain) == 21L)
        check(fallibleSelectorCalls() == calls + 1uL)
        check(fallibleSelectorConstructions() == constructions + 1uL)
        check(scopedInputDrops() == drops + 1uL)

        check(fallibleSelectorRead(handle, bytes, binding, domain) == 31L)
        check(fallibleSelectorCalls() == calls + 2uL)
        check(fallibleSelectorConstructions() == constructions + 1uL)
        check(scopedInputDrops() == drops + 1uL)

        expectedBindingError = "invalid resource ID"
        check(fallibleSelectorRead("bad", bytes, binding, domain) == -1L)
        check(bindingErrors == 1 && domainErrors == 0)
        check(fallibleSelectorCalls() == calls + 2uL)
        check(fallibleSelectorConstructions() == constructions + 2uL)
        check(scopedInputDrops() == drops + 1uL)

        expectedBindingError = "wrong fixed array length"
        check(fallibleSelectorRead("20", ByteArray(0), binding, domain) == -1L)
        check(bindingErrors == 2 && domainErrors == 0)
        check(fallibleSelectorCalls() == calls + 2uL)
        check(fallibleSelectorConstructions() == constructions + 3uL)
        check(scopedInputDrops() == drops + 2uL)

        expectedBindingError = null
        check(fallibleSelectorRead("-8", bytes, binding, domain) == -2L)
        check(bindingErrors == 2 && domainErrors == 1)
        check(fallibleSelectorCalls() == calls + 3uL)
        check(fallibleSelectorConstructions() == constructions + 4uL)
        check(scopedInputDrops() == drops + 3uL)
        check(scopedInputId(handle) == 30L)
    } finally {
        handle.close()
    }
    check(scopedInputDrops() == drops + 4uL)
    val owned = scopedInputNew(42)
    try {
        check(fallibleSelectorTake("20") == 20L)
        check(fallibleSelectorConstructions() == constructions + 5uL)
        check(fallibleSelectorTake(owned) == 42L && owned.isClosed)
        check(fallibleSelectorConstructions() == constructions + 5uL)
        check(scopedInputDrops() == drops + 6uL)
    } finally {
        owned.close()
    }
    println("fallible selector PASS: text, handle, rejection, later decode failure and domain error")
}

private fun checkBorrowedSelector() {
    val first = scopedInputNew(10)
    val retained = scopedInputNew(30)
    val before = scopedInputDrops()
    val bytes = byteArrayOf(1, 2)
    check(scopedInputSelect(first, 0, "20", null, bytes) == 31L)
    check(scopedInputDrops() == before + 1uL)
    check(scopedInputSelect(first, 1, null, retained, bytes) == 41L)
    check(scopedInputDrops() == before + 1uL)

    val wrongLength = JniErrorHandler<Long> {
        check(it == "wrong fixed array length")
        -1L
    }
    check(scopedInputSelect(first, 0, "20", null, ByteArray(0), wrongLength) == -1L)
    check(scopedInputDrops() == before + 2uL)
    check(scopedInputSelect(first, 1, null, retained, ByteArray(0), wrongLength) == -1L)
    check(scopedInputDrops() == before + 2uL)
    check(scopedInputSelect(first, 99, null, null, bytes, JniErrorHandler {
        check(it == "invalid selector")
        -2L
    }) == -2L)
    check(scopedInputDrops() == before + 2uL)
    check(scopedInputSelect(first, "20", bytes) == 31L)
    check(scopedInputDrops() == before + 3uL)
    check(scopedInputSelect(first, retained, bytes) == 41L)
    check(scopedInputDrops() == before + 3uL)
    check(scopedInputSelect(first, "20", ByteArray(0), wrongLength) == -1L)
    check(scopedInputSelect(first, retained, ByteArray(0), wrongLength) == -1L)
    check(scopedInputDrops() == before + 4uL)
    check(scopedInputId(first) == 10L)
    check(scopedInputId(retained) == 30L)
    check(scopedInputSelect(first, retained, bytes) == 41L)
    first.close()
    retained.close()
    check(scopedInputDrops() == before + 6uL)
}

// Run interpreted so inlining and escape analysis cannot hide a new allocation.
internal fun checkSelectorAllocations() {
    val bean = java.lang.management.ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
    check(bean.isThreadAllocatedMemorySupported)
    bean.isThreadAllocatedMemoryEnabled = true
    val thread = Thread.currentThread().id
    val first = scopedInputNew(10)
    val retained = scopedInputNew(30)
    val bytes = byteArrayOf(1, 2)
    val onError = JniErrorHandler<Long> { error(it ?: "unexpected selector failure") }
    val calls = listOf<Pair<() -> Long, () -> Long>>(
        ({ scopedInputSelect(first, 0, "20", null, bytes, onError) }) to
            ({ scopedInputSelect(first, "20", bytes, onError) }),
        ({ scopedInputSelect(first, 1, null, retained, bytes, onError) }) to
            ({ scopedInputSelect(first, retained, bytes, onError) }),
    )
    fun measure(call: () -> Long): Pair<Long, Long> {
        repeat(100) { call() }
        BufferAllocationProbe.startAll()
        val before = bean.getThreadAllocatedBytes(thread)
        repeat(1000) { call() }
        val jvmBytes = bean.getThreadAllocatedBytes(thread) - before
        return BufferAllocationProbe.stop() to jvmBytes
    }
    try {
        for ((index, pair) in calls.withIndex()) {
            val (explicit, typed) = pair
            check(explicit() == typed())
            val expected = measure(explicit)
            val actual = measure(typed)
            check(expected == actual) { "selector arm $index allocation mismatch: $expected vs $actual" }
            println("selector arm $index: explicit and typed each used ${actual.first} native allocations and ${actual.second} JVM bytes in 1000 calls")
        }
    } finally {
        retained.close()
        first.close()
    }
}

private fun checkSummaryHelpers() {
    // Presence gates the selector. A present zero is distinct from absence.
    check(summaryTotalOpt(false, 2, 0, 0.0, null) == -1.0)
    check(summaryTotalOpt(true, 0, 2, 40.0, null) == 40.0)
    check(summaryTotalOpt(true, 0, 0, 0.0, null) == 0.0)
    check(summaryPrefer(2, 40.0, 1, 1.0) == 1L)

    archiveNew().use { archive ->
        fun summary(count: Long, total: Double): SummaryValue {
            archiveStore(archive, 0, count, total, null)
            return requireNotNull(archiveLatest(archive))
        }

        // A null Holder leaves a zero pointer that must never be decoded.
        check(holderTagOr(null, -9L) == -9L)
        summary(4, 8.0).use { held ->
            val holder = Holder(3L, held)
            check(holderTagOr(holder, -9L) == 7L)
            check(held.isClosed)
            val rejected = holderTagOr(holder, -9L) { message ->
                check(message == "null or misaligned allocation pointer")
                -10L
            }
            check(rejected == -10L)
        }
        check(holderTagOr(null, -9L) == -9L)
        summary(5, 12.0).use { fresh ->
            check(holderTagOr(Holder(6L, fresh), -9L) == 11L)
            check(fresh.isClosed)
        }

        summary(3, 99.0).use { fallback ->
            repeat(2) { check(summaryTotalOpt(true, 1, 0, 0.0, fallback) == 99.0) }
            val rejected = summaryTotalOpt(true, 2, 0, 0.0, fallback) { message ->
                check(message == "invalid selector")
                -2.0
            }
            check(rejected == -2.0 && !fallback.isClosed)
            check(summaryTotalOpt(true, 1, 0, 0.0, fallback) == 99.0)
            check(summaryPrefer(1, 1.0, fallback) == 0L)
            check(fallback.isClosed)
        }
        summary(3, 99.0).use { primary ->
            check(summaryPrefer(primary, 1, 1.0) == 1L)
            check(primary.isClosed)
        }
        summary(1, 1.0).use { primary ->
            val rejected = summaryPrefer(primary, primary) { message ->
                check(message == "conflicting input aliases")
                -1L
            }
            check(rejected == -1L && !primary.isClosed)
            check(summaryTotalOpt(true, 1, 0, 0.0, primary) == 1.0)
            summary(3, 99.0).use { fallback ->
                check(summaryPrefer(primary, fallback) == 0L)
                check(primary.isClosed && fallback.isClosed)
            }
        }
    }
}

private fun checkSelectorProducts() {
    val archive = archiveNew()
    archiveStore(archive, 0, 2, 20.0, null)
    val build = { count: Long, total: Double -> "$count/$total" }
    val expected = summaryMerge(0, 2, 20.0, null, 0, 2, 20.0, null, build = build)
    check(expected == "4/40.0")
    check(summaryMerge(2, 20.0, 2, 20.0, build = build) == expected)
    val fallback = requireNotNull(archiveLatest(archive))
    check(summaryMerge(2, 20.0, fallback, build = build) == expected && fallback.isClosed)
    val primary = requireNotNull(archiveLatest(archive))
    check(summaryMerge(primary, 2, 20.0, build = build) == expected && primary.isClosed)
    val first = requireNotNull(archiveLatest(archive))
    val second = requireNotNull(archiveLatest(archive))
    check(summaryMerge(first, second, build = build) == expected && first.isClosed && second.isClosed)
    archive.close()
}

private fun checkScopedInputs() {
    val read = scopedInputNew(10)
    val moved = scopedInputNew(20)
    val before = scopedInputDrops()
    check(scopedInputPair(read, moved) == 30L)
    check(scopedInputDrops() == before + 1uL)
    check(scopedInputId(read) == 10L)
    check(runCatching { scopedInputId(moved) }.isFailure)
    read.close()
    for (mode in 0L..3L) {
        val first = scopedInputNew(if (mode == 3L) 3 else 10)
        val second = scopedInputNew(20)
        val drops = scopedInputDrops()
        val result = runCatching { scopedInputFailure(first, mode, second) { error("unexpected domain error") } }
        if (mode == 0L) check(result.getOrThrow() == 30L) else check(result.isFailure)
        check(runCatching { scopedInputId(first) }.isFailure)
        if (mode == 1L) {
            check(scopedInputDrops() == drops + 1uL)
            check(scopedInputId(second) == 20L)
            second.close()
        } else {
            check(scopedInputDrops() == drops + 2uL)
            check(runCatching { scopedInputId(second) }.isFailure)
        }
    }
}

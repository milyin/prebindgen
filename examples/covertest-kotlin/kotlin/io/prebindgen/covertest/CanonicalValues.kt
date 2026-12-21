package io.prebindgen.covertest

import io.prebindgen.covertest.canonical.*
import io.prebindgen.covertest.localduration.localDurationEcho
import io.prebindgen.covertest.localduration.localDurationInvalid
import io.prebindgen.covertest.localduration.localDurationOptional
import io.prebindgen.covertest.localduration.localDurationOverflow
import io.prebindgen.covertest.model.DurationBoundary
import io.prebindgen.covertest.model.Hold
import io.prebindgen.covertest.model.HoldPolicy
import io.prebindgen.covertest.model.boxedDurationEcho
import io.prebindgen.covertest.model.durationBoundaryEcho
import io.prebindgen.covertest.model.durationEmit
import io.prebindgen.covertest.model.durationOptional
import io.prebindgen.covertest.model.durationOutOfRange
import io.prebindgen.covertest.model.holdEcho
import io.prebindgen.covertest.model.holdPolicyEcho
import io.prebindgen.covertest.model.spanHolderNew
import io.prebindgen.covertest.storage.addMillis

fun checkCanonicalValues() {
    checkBoundedDuration()
    check(addMillis(100L, 50L) == 150L)
    check(addMillis(0L, 0L) == 0L)
    check(addMillis(Long.MAX_VALUE, 1L) == Long.MIN_VALUE)
    check(millisAccumulate(MillisPair(v0 = 11L, v1 = 7L)) == MillisPair(18L, 7L))
    for (millis in listOf(0UL, 1UL, Long.MAX_VALUE.toULong() + 1UL, ULong.MAX_VALUE)) {
        check(localDurationEcho(millis) == millis)
    }
    var durationErrors = 0
    check(localDurationOverflow(onError = io.prebindgen.covertest.JniErrorHandler {
        check(it == "duration milliseconds exceed u64")
        durationErrors += 1
        71UL
    }) == 71UL)
    check(durationErrors == 1)
    println("Binding-local Duration JNI round trip and error recovery passed")
    for (number in listOf(Long.MIN_VALUE, -1L, 0L, Long.MAX_VALUE)) {
        check(canonicalMillisEcho(number) == number)
        check(canonicalMillisOptional(number) == number)
        check(canonicalMillisBorrow(number) == number)
    }
    check(secondsToMicros(-7) == -7_000_000L)
    check(secondsToMicros(Int.MAX_VALUE) == 2_147_483_647_000_000L)
    check(canonicalMillisEchoInt(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(canonicalMillisEchoInt(Int.MAX_VALUE) == Int.MAX_VALUE)
    check(canonicalMillisOptional(null) == null)
    check(canonicalMillisStatic() == 31L)
    check(canonicalMillisViews { first, second -> check(first == 37L && second == first); first + second } == 74L)
    check(canonicalMillisLocal(13) == 13)
    check(canonicalMillisRows(listOf(3L, 7L, 11L)) == listOf(3L, 7L, 11L))
    check(canonicalMillisRows(emptyList()).isEmpty())
    check(canonicalCelsius(22) == 23)
    check(canonicalPercent(null) == null && canonicalPercent(100) == 100)
    check(canonicalPercent(101, onError = JniErrorHandler {
        check(it == "percent outside range: 101"); 42
    }) == 42)
    check(canonicalPercentInvalid(onError = JniErrorHandler {
        check(it == "invalid output percent: 101"); 43
    }) == 43)
    for (text in listOf("hello", "héllo 世界\u0000")) check(canonicalLabelEcho(text) == text)
    check(canonicalLabelEcho("", onError = JniErrorHandler {
        check(it == "empty canonical label"); "recovered"
    }) == "recovered")
    val settings = CanonSettings(3, null, listOf(7, 11), "settings")
    check(canonicalSettings(settings) == settings)
    check(canonicalSettingsRows(listOf(settings, settings.copy(optional = 17))) ==
        listOf(settings, settings.copy(optional = 17)))
    check(canonicalSettingsRows(emptyList()).isEmpty())
    check(canonicalSettingsRows(listOf(settings, settings.copy(label = ""), settings), onError = JniErrorHandler {
        check(it == "empty canonical label"); emptyList()
    }).isEmpty())
    check(canonicalSettings(settings.copy(label = ""), onError = JniErrorHandler { settings }) == settings)
    check(canonicalViewEcho(CanonView(41)) == CanonView(41))
    check(canonicalMillisCallback({ check(it == 19L); it + 1 }) == 20L)
    var notified = false
    canonicalMillisNotify({ check(it == 23L); notified = true })
    check(notified)
    check(canonicalMillisCallbackLocal({ value: Int -> check(value == 29); value + 1 }) == 30L)
    val callbackSettings = canonicalSettingsCallback({
        check(it == CanonSettings(3, null, listOf(7), "callback"))
        it.copy(delay = 5)
    })
    check(callbackSettings.delay == 5L)
    check(canonicalDomainError(7, onError = CanonErrorHandler { error("unexpected $it") }) == 7L)
    check(canonicalDomainError(-1, onBindingError = JniErrorHandler { error(it ?: "binding error") },
        onError = CanonErrorHandler { check(it == 17); 91L }) == 91L)

    check(canonicalPercentCallback({ 101 }))
    var invalidNotified = false
    canonicalPercentNotify({ invalidNotified = true })
    check(!invalidNotified)
    for (bulk in listOf(false, true)) {
        val tokens = listOf(canonicalTokenNew(1), canonicalTokenNew(-2), canonicalTokenNew(3))
        val recover = JniErrorHandler<Long> { check(it == "negative canonical token"); -1L }
        check((if (bulk) canonicalConsumeRowsBulk(tokens, recover) else canonicalConsumeRows(tokens, recover)) == -1L)
        check(tokens[0].isClosed && tokens[1].isClosed && !tokens[2].isClosed)
        check(canonicalLive() == 1L)
        tokens[2].close()
        val failed = if (bulk) canonicalOutputRows(true, JniErrorHandler { emptyList() }) else canonicalOutputRowsPlain(true, JniErrorHandler { emptyList() })
        check(failed.isEmpty() && canonicalLive() == 0L)
        val output = if (bulk) canonicalOutputRows(false) else canonicalOutputRowsPlain(false)
        check(output.map { canonicalTokenValue(it.token) } == listOf(0L,1L,2L))
        output.forEach { it.token.close() }
    }
    var outputCalled = false
    canonicalOutputNotify({ outputCalled = true })
    check(!outputCalled && canonicalLive() == 0L)
    check(canonicalLive() == 0L)
    val token = canonicalTokenNew(47)
    check(canonicalMillisFromToken(token) == 47L)
    check(!token.isClosed && canonicalTokenValue(token) == 47L)
    token.close()
    val first = canonicalTokenNew(1)
    val second = canonicalTokenNew(-2)
    val third = canonicalTokenNew(3)
    check(canonicalConsume(first, second, third,
        onError = CanonErrorHandler { error("unexpected domain error") },
        onBindingError = JniErrorHandler {
            check(it == "negative canonical token")
            check(first.isClosed && second.isClosed && !third.isClosed)
            // Recovery happens after the native call and after handle locks release.
            check(canonicalTokenValue(third) == 3L)
            -1L
        }) == -1L)
    check(canonicalLive() == 1L)
    third.close()
    var scoped: CanonToken? = null
    val returned = canonicalOwnedCallback({
        check(canonicalTokenValue(it) == 53L)
        scoped = it
        canonicalTokenNew(54)
    })
    check(scoped!!.isClosed && !returned.isClosed)
    check(canonicalTokenValue(returned) == 54L)
    returned.close()
    check(canonicalLive() == 0L)
}

internal fun checkBoundedDuration() {
    checkDurationCalls()
    checkDurationFields()
    checkHoldDurations()
    checkLocalBoundedDuration()
    checkBoundedDurationAllocations()
    val largest = ULong.MAX_VALUE - 1uL
    check(boundedDurationOptional(null) == null)
    for (ms in listOf(0uL, Long.MAX_VALUE.toULong() + 1uL, largest)) {
        check(boundedDurationOptional(ms) == ms)
        check(boundedDurationRequired(ms) == ms)
    }

    val native = JNINative::class.java.declaredMethods.single {
        it.name.startsWith("call_bounded_duration_optional_")
    }
    check(native.returnType == java.lang.Long.TYPE)
    check(native.parameterCount == 2 && native.parameterTypes.first() == java.lang.Long.TYPE)
    for (bits in listOf(-1L, 0L, Long.MIN_VALUE, -2L)) {
        check(native.invokePacket(bits).contentEquals(arrayOf(null, bits)))
    }

    check(boundedDurationOptional(ULong.MAX_VALUE, onError = JniErrorHandler {
        check(it == "invalid option payload"); 41uL
    }) == 41uL)
    check(boundedDurationRequired(ULong.MAX_VALUE, onError = JniErrorHandler {
        check(it == "conversion representation outside valid_range"); 42uL
    }) == 42uL)
    check(boundedDurationInvalid(false, onError = JniErrorHandler {
        check(it == "conversion representation outside valid_range"); 43uL
    }) == 43uL)
    check(boundedDurationInvalid(true, onError = JniErrorHandler {
        check(it == "Duration milliseconds exceed u64"); 44uL
    }) == 44uL)
}

private fun checkDurationCalls() {
    val day = 86_400_000uL
    val native = JNINative::class.java.declaredMethods.single {
        it.name.startsWith("call_duration_optional_")
    }
    check(native.parameterCount == 2 && native.parameterTypes.first() == java.lang.Long.TYPE)
    check(native.returnType == java.lang.Long.TYPE)
    val marker = day + 1uL
    check(native.invokePacket(marker.toLong()).contentEquals(arrayOf(null, marker.toLong())))
    check(durationOptional(null) == null)

    val values = listOf(0uL, 12_345uL, day)
    val received = mutableListOf<ULong>()
    val callback = DurationCallback { received += it }
    for ((index, ms) in values.withIndex()) {
        val boxed: ULong = boxedDurationEcho(ms)
        check(boxed == ms)
        check(durationOptional(ms) == ms)
        durationEmit(ms, callback)
        check(received == values.take(index + 1))
    }

    val rangeError = "conversion representation outside valid_range"
    val errors = mutableListOf<String?>()
    val recover = JniErrorHandler<ULong?> { errors += it; 17uL }
    fun checkError(expected: String) {
        check(errors.single() == expected)
        errors.clear()
    }

    for (invalid in listOf(marker, marker + 1uL)) {
        check(boxedDurationEcho(invalid, onError = JniErrorHandler { errors += it; 17uL }) == 17uL)
        checkError(rangeError)
        check(boxedDurationEcho(day) == day)
        check(durationOptional(invalid, onError = recover) == 17uL)
        checkError(if (invalid == marker) "invalid option payload" else rangeError)
        durationEmit(invalid, callback, onError = JniErrorHandler { errors += it })
        checkError(rangeError)
        check(received == values)
    }

    // Some(marker) must report an output error before Kotlin can decode it as null.
    check(durationOutOfRange(onError = recover) == 17uL)
    checkError(rangeError)
    check(durationOptional(day) == day)
    durationEmit(day, callback)
    check(received == values + day)
}

private fun checkDurationFields() {
    val day = 86_400_000uL
    val distinct = DurationBoundary(7uL, 12_345uL)
    val records = listOf(
        DurationBoundary(0uL, null), distinct, DurationBoundary(day, 1uL), DurationBoundary(0uL, day),
    )
    for (record in records) {
        check(durationBoundaryEcho(record) == record)
    }

    spanHolderNew(-1L, 9uL, 3L) { present, required, delay ->
        check(!present && required == null && delay == null)
    }
    spanHolderNew(0L, 0uL, 0L) { present, required, delay ->
        check(present && required == 0uL && delay == 0uL)
    }
    spanHolderNew(0L, 5uL, -1L) { present, required, delay ->
        check(present && required == 5uL && delay == null)
    }

    // Both results use a two-long success callback. The builder derives presence in Kotlin.
    val long = java.lang.Long.TYPE
    for ((name, arity) in listOf("duration_boundary_echo" to 2, "span_holder_new" to 3)) {
        val native = JNINative::class.java.declaredMethods.single { it.name.startsWith("call_${name}_") }
        check(native.parameterTypes.dropLast(1) == List(arity) { long })
        native.parameterTypes.last().getDeclaredMethod("success0", long, long)
    }

    val rangeError = "conversion representation outside valid_range"
    fun rejectInput(record: DurationBoundary, expected: String) {
        val recovered = durationBoundaryEcho(record, onError = JniErrorHandler {
            check(it == expected)
            distinct
        })
        check(recovered == distinct)
        check(durationBoundaryEcho(distinct) == distinct)
    }
    fun rejectOutput(required: ULong, delay: Long) {
        val recovered = spanHolderNew(0L, required, delay, onError = JniErrorHandler {
            check(it == rangeError)
            true
        }) { _, _, _ -> error("invalid span reached the builder") }
        check(recovered)
        spanHolderNew(0L, day, 12_345L) { present, req, del ->
            check(present && req == day && del == 12_345uL)
        }
    }

    // The first invalid value is also the wire marker. Exercise the range check
    // beyond it as well, including the native decoder for a present delay.
    for (invalid in listOf(day + 1uL, day + 2uL)) {
        rejectInput(DurationBoundary(invalid, 1uL), rangeError)
        rejectInput(DurationBoundary(7uL, invalid), if (invalid == day + 1uL) "invalid option payload" else rangeError)
        rejectOutput(invalid, 1L)
        rejectOutput(7uL, invalid.toLong())
    }
}

private fun checkHoldDurations() {
    val day = 86_400_000uL
    val holds = listOf(
        Hold.Indefinite, Hold.For(0uL), Hold.For(7uL), Hold.For(99uL), Hold.For(12_345uL), Hold.For(day),
    )
    val gracePeriods = holds + null
    for (hold in holds) {
        check(holdEcho(hold) == hold) { "Hold changed on round trip: $hold" }
        for (grace in gracePeriods) {
            val policy = HoldPolicy(hold, grace)
            check(holdPolicyEcho(policy) == policy) { "Hold policy changed on round trip: $policy" }
        }
    }

    fun <T> reject(fallback: T, call: (JniErrorHandler<T>) -> T) {
        var errors = 0
        val recovered = call(JniErrorHandler {
            check(it == "conversion representation outside valid_range")
            errors++
            fallback
        })
        check(errors == 1 && recovered == fallback)
    }

    val invalid = Hold.For(day + 1uL)
    val limit = Hold.For(day)
    reject<Hold>(Hold.Indefinite) { holdEcho(invalid, onError = it) }
    check(holdEcho(limit) == limit)

    val valid = HoldPolicy(Hold.For(7uL), Hold.For(99uL))
    val fallback = HoldPolicy(Hold.Indefinite, null)
    for (policy in listOf(valid.copy(hold = invalid), valid.copy(grace = invalid))) {
        reject(fallback) { holdPolicyEcho(policy, onError = it) }
        check(holdPolicyEcho(valid) == valid)
    }
}

internal fun checkLocalBoundedDuration() {
    check(localDurationOptional(null) == null)
    for (ms in listOf(0uL, Long.MIN_VALUE.toULong(), ULong.MAX_VALUE - 1uL)) {
        check(localDurationOptional(ms) == ms)
    }

    val native = JNINative::class.java.declaredMethods.single {
        it.name.startsWith("call_local_duration_optional_")
    }
    check(native.returnType == java.lang.Long.TYPE)
    check(native.parameterCount == 2 && native.parameterTypes.first() == java.lang.Long.TYPE)
    for (bits in listOf(-1L, 0L, Long.MIN_VALUE, -2L)) {
        check(native.invokePacket(bits).contentEquals(arrayOf(null, bits)))
    }

    check(localDurationOptional(ULong.MAX_VALUE, onError = JniErrorHandler {
        check(it == "invalid option payload"); 41uL
    }) == 41uL)
    check(localDurationInvalid(false, onError = JniErrorHandler {
        check(it == "conversion representation outside valid_range"); 43uL
    }) == 43uL)
    check(localDurationInvalid(true, onError = JniErrorHandler {
        check(it == "duration milliseconds exceed u64"); 44uL
    }) == 44uL)
}

private fun checkBoundedDurationAllocations() {
    fun checkCalls(echo: (ULong?) -> ULong?) {
        val present = ULong.MAX_VALUE - 1uL
        check(echo(null) == null && echo(present) == present)
        BufferAllocationProbe.startAll()
        val allocations: Long
        try {
            repeat(1000) { index ->
                val expected = if (index % 2 == 0) null else present
                check(echo(expected) == expected)
            }
        } finally {
            allocations = BufferAllocationProbe.stop()
        }
        check(allocations == 0L) { "optional Duration allocated $allocations times in native code" }
    }
    checkCalls { boundedDurationOptional(it) }
    checkCalls { localDurationOptional(it) }
    println("Captured and binding-local optional Duration each used zero native allocations across 1000 warmed calls")
}

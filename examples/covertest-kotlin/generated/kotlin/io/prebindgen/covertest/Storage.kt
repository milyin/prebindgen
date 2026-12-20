@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest

public interface StorageApi : AutoCloseable {
    public val isClosed: kotlin.Boolean
    public fun take(): Storage
    public fun len(onError: io.prebindgen.covertest.JniErrorHandler<Long> = __pb_call_binding_storage_len_dac1850bb318e9ad_e2eb53882a6db8be_default_1()): Long
    public fun <R> summary(onError: io.prebindgen.covertest.JniErrorHandler<R> = __pb_call_binding_storage_summary_f3315f448baba55f_e9fad5e710869267_default_1(), build: (Long, Double) -> R): R
    public fun matches(expectedVariant: Int, expectedVariant0Count: Long, expectedVariant0Total: Double, expectedVariant1: io.prebindgen.covertest.analytics.SummaryValue?, onError: io.prebindgen.covertest.JniErrorHandler<Boolean> = __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8_default_5()): Boolean
    public fun matches(expectedCount: Long, expectedTotal: Double, onError: io.prebindgen.covertest.JniErrorHandler<Boolean> = __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8_default_5()): Boolean
    public fun matches(expected: io.prebindgen.covertest.analytics.SummaryValue, onError: io.prebindgen.covertest.JniErrorHandler<Boolean> = __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8_default_5()): Boolean
}

public class Storage internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw), StorageApi, CovResource {
    override val handleType: Long get() = 3229171378411649986L
    public override fun take(): Storage = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Storage(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_Storage_9651261943550368(raw) }

    public override fun len(onError: io.prebindgen.covertest.JniErrorHandler<Long>): Long = __pb_call_binding_storage_len_dac1850bb318e9ad_e2eb53882a6db8be(this, onError)

    public override fun <R> summary(onError: io.prebindgen.covertest.JniErrorHandler<R>, build: (Long, Double) -> R): R = __pb_call_binding_storage_summary_f3315f448baba55f_e9fad5e710869267(this, onError, build)

    public override fun matches(expectedVariant: Int, expectedVariant0Count: Long, expectedVariant0Total: Double, expectedVariant1: io.prebindgen.covertest.analytics.SummaryValue?, onError: io.prebindgen.covertest.JniErrorHandler<Boolean>): Boolean = __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8(this, expectedVariant, expectedVariant0Count, expectedVariant0Total, expectedVariant1, onError)

    public override fun matches(expectedCount: Long, expectedTotal: Double, onError: io.prebindgen.covertest.JniErrorHandler<Boolean>): Boolean = this.matches(expectedVariant = 0, expectedVariant0Count = expectedCount, expectedVariant0Total = expectedTotal, expectedVariant1 = null, onError = onError)

    public override fun matches(expected: io.prebindgen.covertest.analytics.SummaryValue, onError: io.prebindgen.covertest.JniErrorHandler<Boolean>): Boolean = this.matches(expectedVariant = 1, expectedVariant0Count = 0L, expectedVariant0Total = 0.0, expectedVariant1 = expected, onError = onError)
}

private fun __pb_call_binding_storage_len_dac1850bb318e9ad_e2eb53882a6db8be_default_1(): io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_binding_storage_len_dac1850bb318e9ad_e2eb53882a6db8be(s: io.prebindgen.covertest.Storage, onError: io.prebindgen.covertest.JniErrorHandler<Long>): Long = run {
    val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_binding_storage_len_dac1850bb318e9ad_e2eb53882a6db8be(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

private fun <R> __pb_call_binding_storage_summary_f3315f448baba55f_e9fad5e710869267_default_1(): io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun <R> __pb_call_binding_storage_summary_f3315f448baba55f_e9fad5e710869267(s: io.prebindgen.covertest.Storage, onError: io.prebindgen.covertest.JniErrorHandler<R>, build: (Long, Double) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Double2_ErrorEmpty_a4ec6c8f44b5ff7d.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_binding_storage_summary_f3315f448baba55f_e9fad5e710869267(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    build(returnCapture.s0, returnCapture.s1)
    } finally { returnCapture.release() }
}

private fun __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8_default_5(): io.prebindgen.covertest.JniErrorHandler<Boolean> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8(s: io.prebindgen.covertest.Storage, expectedVariant: Int, expectedVariant0Count: Long, expectedVariant0Total: Double, expectedVariant1: io.prebindgen.covertest.analytics.SummaryValue?, onError: io.prebindgen.covertest.JniErrorHandler<Boolean>): Boolean = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; val __pb_handle1: io.prebindgen.covertest.NativeHandle? = try { if (expectedVariant == 1) requireNotNull(expectedVariant1) { "null handle" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0, __pb_handle1) { val ownership = LongArray(1) { -1L }
        try { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { expectedVariant } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { expectedVariant0Count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { expectedVariant0Total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { __pb_handle1?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { ownership } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_binding_storage_matches_summary_29fb479a5352f533_79b61170a15c07a8(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } finally { if (ownership[0] >= 0L) { val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { it.markConsumed() }; __pb_handle1?.let { __pb_consume(it) } } else { var remaining = -1L - ownership[0]; val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { handle -> if (remaining > 0L) { handle.markConsumed(); remaining-- } }; __pb_handle1?.let { __pb_consume(it) } } } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

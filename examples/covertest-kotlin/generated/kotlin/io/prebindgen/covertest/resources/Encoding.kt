@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class Encoding internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = -3823349768490824437L
    public fun take(): Encoding = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Encoding(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_Encoding_765a3610d25ba38e(raw) }

    public fun encodingGetId(onError: io.prebindgen.covertest.JniErrorHandler<Int> = __pb_call_encoding_get_id_a8468d75fb1a3335_default_1()): Int = __pb_call_encoding_get_id_a8468d75fb1a3335(this, onError)

    public fun encodingGetSchema(onError: io.prebindgen.covertest.JniErrorHandler<ByteArray?> = __pb_call_encoding_get_schema_1377274fa75549f5_default_1()): ByteArray? = __pb_call_encoding_get_schema_1377274fa75549f5(this, onError)
}

private fun __pb_call_encoding_get_id_a8468d75fb1a3335_default_1(): io.prebindgen.covertest.JniErrorHandler<Int> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_encoding_get_id_a8468d75fb1a3335(encoding: io.prebindgen.covertest.resources.Encoding, onError: io.prebindgen.covertest.JniErrorHandler<Int>): Int = run {
    val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { encoding } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_encoding_get_id_a8468d75fb1a3335(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

private fun __pb_call_encoding_get_schema_1377274fa75549f5_default_1(): io.prebindgen.covertest.JniErrorHandler<ByteArray?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_encoding_get_schema_1377274fa75549f5(encoding: io.prebindgen.covertest.resources.Encoding, onError: io.prebindgen.covertest.JniErrorHandler<ByteArray?>): ByteArray? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { encoding } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_encoding_get_schema_1377274fa75549f5(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != null) {
            }

if (nativeResult != null) nativeResult as ByteArray else null
    } finally { returnCapture.release() }
}

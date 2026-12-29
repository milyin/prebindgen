@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class HeldReplyError internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = 2014518523350566712L
    public fun take(): HeldReplyError = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = HeldReplyError(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_HeldReplyError_5eeefde753fb897e(raw) }

    public fun heldReplyErrorGetPayload(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes> = __pb_call_held_reply_error_get_payload_6b0d2f802bdda253_default_1()): io.prebindgen.covertest.resources.ZBytes = __pb_call_held_reply_error_get_payload_6b0d2f802bdda253(this, onError)
}

private fun __pb_call_held_reply_error_get_payload_6b0d2f802bdda253_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_held_reply_error_get_payload_6b0d2f802bdda253(error_f6778bffb5e00e22: io.prebindgen.covertest.resources.HeldReplyError, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes>): io.prebindgen.covertest.resources.ZBytes = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { error_f6778bffb5e00e22 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_reply_error_get_payload_6b0d2f802bdda253(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.ZBytes? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.ZBytes? = null
        try {
            output0 = io.prebindgen.covertest.resources.ZBytes(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

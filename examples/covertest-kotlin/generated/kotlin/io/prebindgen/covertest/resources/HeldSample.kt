@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class HeldSample internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = -1466882835657488052L
    public fun take(): HeldSample = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = HeldSample(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_HeldSample_4fa9b9cc1d314f36(raw) }

    public fun heldSampleGetPayload(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes> = __pb_call_held_sample_get_payload_9bf3f7d226df8ec6_default_1()): io.prebindgen.covertest.resources.ZBytes = __pb_call_held_sample_get_payload_9bf3f7d226df8ec6(this, onError)

    public fun heldSampleGetAttachment(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = __pb_call_held_sample_get_attachment_d030f9a083651bc5_default_1()): io.prebindgen.covertest.resources.ZBytes? = __pb_call_held_sample_get_attachment_d030f9a083651bc5(this, onError)
}

private fun __pb_call_held_sample_get_payload_9bf3f7d226df8ec6_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_held_sample_get_payload_9bf3f7d226df8ec6(sample: io.prebindgen.covertest.resources.HeldSample, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes>): io.prebindgen.covertest.resources.ZBytes = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { sample } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_sample_get_payload_9bf3f7d226df8ec6(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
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

private fun __pb_call_held_sample_get_attachment_d030f9a083651bc5_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_held_sample_get_attachment_d030f9a083651bc5(sample: io.prebindgen.covertest.resources.HeldSample, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?>): io.prebindgen.covertest.resources.ZBytes? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { sample } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_sample_get_attachment_d030f9a083651bc5(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.ZBytes? = null
             if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.ZBytes? = null
        try {
            if (nativeResult != 0L) {
            output0 = io.prebindgen.covertest.resources.ZBytes(nativeResult)
            }
            if (nativeResult != 0L) requireNotNull(output0) else null
        } catch (failure: Throwable) {
            if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

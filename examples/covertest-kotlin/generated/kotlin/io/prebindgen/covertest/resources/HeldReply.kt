@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class HeldReply internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = 9008509293719581820L
    public fun take(): HeldReply = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = HeldReply(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_HeldReply_001a8665e88aa2ec(raw) }

    public fun heldReplyGetSample(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldSample?> = __pb_call_held_reply_get_sample_0919855739ec62cc_default_1()): io.prebindgen.covertest.resources.HeldSample? = __pb_call_held_reply_get_sample_0919855739ec62cc(this, onError)

    public fun heldReplyGetErr(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldReplyError?> = __pb_call_held_reply_get_err_1f899e691705caa6_default_1()): io.prebindgen.covertest.resources.HeldReplyError? = __pb_call_held_reply_get_err_1f899e691705caa6(this, onError)
}

private fun __pb_call_held_reply_get_sample_0919855739ec62cc_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldSample?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_held_reply_get_sample_0919855739ec62cc(reply: io.prebindgen.covertest.resources.HeldReply, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldSample?>): io.prebindgen.covertest.resources.HeldSample? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { reply } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_reply_get_sample_0919855739ec62cc(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.HeldSample? = null
             if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldSample_4fa9b9cc1d314f36(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.HeldSample? = null
        try {
            if (nativeResult != 0L) {
            output0 = io.prebindgen.covertest.resources.HeldSample(nativeResult)
            }
            if (nativeResult != 0L) requireNotNull(output0) else null
        } catch (failure: Throwable) {
            if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldSample_4fa9b9cc1d314f36(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

private fun __pb_call_held_reply_get_err_1f899e691705caa6_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldReplyError?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_held_reply_get_err_1f899e691705caa6(reply: io.prebindgen.covertest.resources.HeldReply, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldReplyError?>): io.prebindgen.covertest.resources.HeldReplyError? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { reply } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_reply_get_err_1f899e691705caa6(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.HeldReplyError? = null
             if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldReplyError_5eeefde753fb897e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.HeldReplyError? = null
        try {
            if (nativeResult != 0L) {
            output0 = io.prebindgen.covertest.resources.HeldReplyError(nativeResult)
            }
            if (nativeResult != 0L) requireNotNull(output0) else null
        } catch (failure: Throwable) {
            if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldReplyError_5eeefde753fb897e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.members.model

public class Key internal constructor(raw: Long) : io.prebindgen.covertest.members.GcNativeHandle(raw, { io.prebindgen.covertest.members.JNINative.drop_Key_cf5cb6be5bb2f9b8(it) }) {
    override val handleType: Long get() = 1806356980687561023L
    public fun take(): Key = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Key(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.members.JNINative.drop_Key_cf5cb6be5bb2f9b8(raw) }

    public fun asStr(onError: io.prebindgen.covertest.members.JniErrorHandler<String> = __pb_call_binding_key_as_str_7584e166b2d67680_46214b515712e8af_default_1()): String = __pb_call_binding_key_as_str_7584e166b2d67680_46214b515712e8af(this, onError)

    public fun append(suffix: String, onError: io.prebindgen.covertest.members.JniErrorHandler<Unit> = __pb_call_key_append_ecf2387125eb4e52_default_2()): Unit = __pb_call_key_append_ecf2387125eb4e52(this, suffix, onError)

    public fun consume(onError: io.prebindgen.covertest.members.JniErrorHandler<ULong> = __pb_call_key_consume_6b8ddb40e9ec3de5_default_1()): ULong = __pb_call_key_consume_6b8ddb40e9ec3de5(this, onError)

    public companion object {
        public fun newKey(text: String, onError: io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Key> = __pb_call_key_new_df0e93b0f600fe0b_default_1()): io.prebindgen.covertest.members.model.Key = __pb_call_key_new_df0e93b0f600fe0b(text, onError)
    }
}

private fun __pb_call_binding_key_as_str_7584e166b2d67680_46214b515712e8af_default_1(): io.prebindgen.covertest.members.JniErrorHandler<String> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_binding_key_as_str_7584e166b2d67680_46214b515712e8af(key: io.prebindgen.covertest.members.model.Key, onError: io.prebindgen.covertest.members.JniErrorHandler<String>): String = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.members.NativeHandle? = try { key } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.members.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_binding_key_as_str_7584e166b2d67680_46214b515712e8af(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
}

private fun __pb_call_key_append_ecf2387125eb4e52_default_2(): io.prebindgen.covertest.members.JniErrorHandler<Unit> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_key_append_ecf2387125eb4e52(key: io.prebindgen.covertest.members.model.Key, suffix: String, onError: io.prebindgen.covertest.members.JniErrorHandler<Unit>): Unit = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.members.NativeHandle? = try { key } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.members.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { suffix } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_key_append_ecf2387125eb4e52(nativeArgument0, nativeArgument1, nativeArgument2) } } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

private fun __pb_call_key_consume_6b8ddb40e9ec3de5_default_1(): io.prebindgen.covertest.members.JniErrorHandler<ULong> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_key_consume_6b8ddb40e9ec3de5(key: io.prebindgen.covertest.members.model.Key, onError: io.prebindgen.covertest.members.JniErrorHandler<ULong>): ULong = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.members.NativeHandle? = try { key } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.members.withGcHandleLocks(__pb_handle0) { val ownership = LongArray(1) { -1L }
        try { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { ownership } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_key_consume_6b8ddb40e9ec3de5(nativeArgument0, nativeArgument1, nativeArgument2) } } finally { if (ownership[0] >= 0L) { val __pb_consume: (io.prebindgen.covertest.members.NativeHandle) -> Unit = { it.markConsumed() }; __pb_handle0?.let { __pb_consume(it) } } else { var remaining = -1L - ownership[0]; val __pb_consume: (io.prebindgen.covertest.members.NativeHandle) -> Unit = { handle -> if (remaining > 0L) { handle.markConsumed(); remaining-- } }; __pb_handle0?.let { __pb_consume(it) } } } } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    (nativeResult).toULong()
    } finally { returnCapture.release() }
}

private fun __pb_call_key_new_df0e93b0f600fe0b_default_1(): io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Key> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_key_new_df0e93b0f600fe0b(text: String, onError: io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Key>): io.prebindgen.covertest.members.model.Key = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { text } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_key_new_df0e93b0f600fe0b(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.members.model.Key? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.members.JNINative.drop_Key_cf5cb6be5bb2f9b8(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.members.model.Key? = null
        try {
            output0 = io.prebindgen.covertest.members.model.Key(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.members.JNINative.drop_Key_cf5cb6be5bb2f9b8(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

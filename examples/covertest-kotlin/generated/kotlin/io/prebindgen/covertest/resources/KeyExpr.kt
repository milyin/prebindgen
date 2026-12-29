@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class KeyExpr internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = 6535869898019737719L
    public fun take(): KeyExpr = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = KeyExpr(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_KeyExpr_4dc47b46c8475305(raw) }

    public fun keyexprAsStr(onError: io.prebindgen.covertest.JniErrorHandler<String> = __pb_call_keyexpr_as_str_202223d17d1ddb86_default_1()): String = __pb_call_keyexpr_as_str_202223d17d1ddb86(this, onError)
}

private fun __pb_call_keyexpr_as_str_202223d17d1ddb86_default_1(): io.prebindgen.covertest.JniErrorHandler<String> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_keyexpr_as_str_202223d17d1ddb86(key: io.prebindgen.covertest.resources.KeyExpr, onError: io.prebindgen.covertest.JniErrorHandler<String>): String = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { key } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_keyexpr_as_str_202223d17d1ddb86(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
}

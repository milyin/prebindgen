@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.members.model

public fun asStr(key: io.prebindgen.covertest.members.model.Key, onError: io.prebindgen.covertest.members.JniErrorHandler<String> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }): String = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.members.NativeHandle? = try { key } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.members.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_binding_key_as_str_3515b43a51222477_da8e9c2c76447cb0(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
}

public fun rowNew(`value`: Long, tag: ByteArray, onError: io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Row> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.members.model.Row = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Long_ByteArray2_ErrorEmpty_ba4ae63caa9287c1.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_binding_row_new_46adf2b65fd351e2_4362511d4f116cbb(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.members.model.Row(returnCapture.s0, returnCapture.s1 as ByteArray)
    } finally { returnCapture.release() }
}

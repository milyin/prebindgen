@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.perftest.bytes

public fun encodingFactoryCalls(onError: io.prebindgen.perftest.JniErrorHandler<Int> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Int = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.perftest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_encoding_factory_calls_6c220d6089e26a75(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

public val ENCODING_DEMO_BYTES: String by kotlin.lazy {
    val onError = io.prebindgen.perftest.JniErrorHandler<String> { message -> kotlin.error(message ?: "constant binding failed") }
    run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call___pb_constant_encoding_demo_bytes_80d67db036acbda9_d00d4b640d9f5ca1(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
    }
}

public val ENCODING_DEMO_BYTES_ID: Int by kotlin.lazy {
    val onError = io.prebindgen.perftest.JniErrorHandler<Int> { message -> kotlin.error(message ?: "constant binding failed") }
    run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.perftest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call___pb_constant_encoding_demo_bytes_id_d6c26eca5a38cd5e_6b781cef6bb72298(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
    }
}

public val ENCODING_DEMO_TEXT: String by kotlin.lazy {
    val onError = io.prebindgen.perftest.JniErrorHandler<String> { message -> kotlin.error(message ?: "constant binding failed") }
    run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call___pb_constant_encoding_demo_text_9d3247ca37aea480_d3f498e9c76d838d(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
    }
}

public val ENCODING_DEMO_TEXT_ID: Int by kotlin.lazy {
    val onError = io.prebindgen.perftest.JniErrorHandler<Int> { message -> kotlin.error(message ?: "constant binding failed") }
    run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.perftest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call___pb_constant_encoding_demo_text_id_34f7dae9b7e0a10d_35f3849f8a6378fb(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
    }
}

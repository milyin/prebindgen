@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.localduration

public fun localDurationEcho(`value`: ULong, onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { `value`.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_local_duration_echo_88754b35dc73b88d(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun localDurationOverflow(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_local_duration_overflow_0d78a476f8433a60(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun localDurationOptional(value_c2da6115cd444ccd: ULong?, onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { if (value_c2da6115cd444ccd != null) run { val value = requireNotNull(value_c2da6115cd444ccd).toLong(); require(value != -1L) { "invalid option payload" }; value } else -1L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_local_duration_optional_9efd7439436ab710(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
                if (nativeResult != -1L) {
            }

if (nativeResult != -1L) (nativeResult).toULong() else null
}

public fun localDurationInvalid(overflow: Boolean, onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { overflow } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_local_duration_invalid_9919256610763fd1(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
                if (nativeResult != -1L) {
            }

if (nativeResult != -1L) (nativeResult).toULong() else null
}

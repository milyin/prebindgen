@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public class Query internal constructor(raw: Long) : io.prebindgen.covertest.GcNativeHandle(raw, { io.prebindgen.covertest.JNINative.drop_Query_d3f0ccaaa550367d(it) }) {
    override val handleType: Long get() = -1871915283343660423L
    public fun take(): Query = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Query(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_Query_d3f0ccaaa550367d(raw) }

    public fun queryGetKeyExpr(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.KeyExpr> = __pb_call_query_get_key_expr_b5d9492bdbc74496_default_1()): io.prebindgen.covertest.resources.KeyExpr = __pb_call_query_get_key_expr_b5d9492bdbc74496(this, onError)

    public fun queryGetParameters(onError: io.prebindgen.covertest.JniErrorHandler<String> = __pb_call_query_get_parameters_fb651b37fb28dd97_default_1()): String = __pb_call_query_get_parameters_fb651b37fb28dd97(this, onError)

    public fun queryGetPayload(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = __pb_call_query_get_payload_93b87d4803e41eeb_default_1()): io.prebindgen.covertest.resources.ZBytes? = __pb_call_query_get_payload_93b87d4803e41eeb(this, onError)

    public fun queryGetEncoding(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.Encoding?> = __pb_call_query_get_encoding_b0434ae6bd1f592a_default_1()): io.prebindgen.covertest.resources.Encoding? = __pb_call_query_get_encoding_b0434ae6bd1f592a(this, onError)

    public fun queryGetAttachment(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = __pb_call_query_get_attachment_ea918b49666b77c3_default_1()): io.prebindgen.covertest.resources.ZBytes? = __pb_call_query_get_attachment_ea918b49666b77c3(this, onError)

    public fun queryGetAcceptsReplies(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ReplyKeyExpr> = __pb_call_query_get_accepts_replies_40f53f1d1cfca560_default_1()): io.prebindgen.covertest.resources.ReplyKeyExpr = __pb_call_query_get_accepts_replies_40f53f1d1cfca560(this, onError)
}

private fun __pb_call_query_get_key_expr_b5d9492bdbc74496_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.KeyExpr> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_key_expr_b5d9492bdbc74496(query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.KeyExpr>): io.prebindgen.covertest.resources.KeyExpr = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_key_expr_b5d9492bdbc74496(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.KeyExpr? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_KeyExpr_4dc47b46c8475305(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.KeyExpr? = null
        try {
            output0 = io.prebindgen.covertest.resources.KeyExpr(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_KeyExpr_4dc47b46c8475305(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

private fun __pb_call_query_get_parameters_fb651b37fb28dd97_default_1(): io.prebindgen.covertest.JniErrorHandler<String> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_parameters_fb651b37fb28dd97(Query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<String>): String = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { Query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_parameters_fb651b37fb28dd97(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as String
    } finally { returnCapture.release() }
}

private fun __pb_call_query_get_payload_93b87d4803e41eeb_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_payload_93b87d4803e41eeb(query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?>): io.prebindgen.covertest.resources.ZBytes? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_payload_93b87d4803e41eeb(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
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

private fun __pb_call_query_get_encoding_b0434ae6bd1f592a_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.Encoding?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_encoding_b0434ae6bd1f592a(query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.Encoding?>): io.prebindgen.covertest.resources.Encoding? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_encoding_b0434ae6bd1f592a(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.Encoding? = null
             if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Encoding_765a3610d25ba38e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.Encoding? = null
        try {
            if (nativeResult != 0L) {
            output0 = io.prebindgen.covertest.resources.Encoding(nativeResult)
            }
            if (nativeResult != 0L) requireNotNull(output0) else null
        } catch (failure: Throwable) {
            if (nativeResult != 0L) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Encoding_765a3610d25ba38e(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

private fun __pb_call_query_get_attachment_ea918b49666b77c3_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_attachment_ea918b49666b77c3(query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ZBytes?>): io.prebindgen.covertest.resources.ZBytes? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_attachment_ea918b49666b77c3(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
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

private fun __pb_call_query_get_accepts_replies_40f53f1d1cfca560_default_1(): io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ReplyKeyExpr> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_query_get_accepts_replies_40f53f1d1cfca560(query: io.prebindgen.covertest.resources.Query, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ReplyKeyExpr>): io.prebindgen.covertest.resources.ReplyKeyExpr = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { query } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_get_accepts_replies_40f53f1d1cfca560(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.resources.ReplyKeyExpr.fromWire(nativeResult)
    } finally { returnCapture.release() }
}

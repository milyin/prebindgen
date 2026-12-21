@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.esc_pkg

public class Esc_Probe internal constructor(raw: Long) : io.prebindgen.covertest.esc_pkg.NativeHandle(raw) {
    override val handleType: Long get() = -1884207526850516181L
    public fun take(): Esc_Probe = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Esc_Probe(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.esc_pkg.Cov_Native.drop_BulkHandle_393b82dfa5eaa2d5(raw) }

    public fun escapeProbeValue(onError: io.prebindgen.covertest.esc_pkg.JniErrorHandler<Long> = __pb_call_bulk_handle_value_4d14e8e3b89bd1bd_default_1()): Long = __pb_call_bulk_handle_value_4d14e8e3b89bd1bd(this, onError)

    public companion object {
        public fun escapeProbeNew(`value`: Long, onError: io.prebindgen.covertest.esc_pkg.JniErrorHandler<io.prebindgen.covertest.esc_pkg.Esc_Probe> = __pb_call_bulk_handle_new_e5a9aa77fa861745_default_1()): io.prebindgen.covertest.esc_pkg.Esc_Probe = __pb_call_bulk_handle_new_e5a9aa77fa861745(`value`, onError)
    }
}

private fun __pb_call_bulk_handle_new_e5a9aa77fa861745_default_1(): io.prebindgen.covertest.esc_pkg.JniErrorHandler<io.prebindgen.covertest.esc_pkg.Esc_Probe> = io.prebindgen.covertest.esc_pkg.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_bulk_handle_new_e5a9aa77fa861745(`value`: Long, onError: io.prebindgen.covertest.esc_pkg.JniErrorHandler<io.prebindgen.covertest.esc_pkg.Esc_Probe>): io.prebindgen.covertest.esc_pkg.Esc_Probe = run {
    val returnCapture = io.prebindgen.covertest.esc_pkg.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.esc_pkg.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.esc_pkg.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.esc_pkg.Cov_Native.call_bulk_handle_new_e5a9aa77fa861745(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.esc_pkg.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.esc_pkg.Esc_Probe? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.esc_pkg.Cov_Native.drop_BulkHandle_393b82dfa5eaa2d5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.esc_pkg.Esc_Probe? = null
        try {
            output0 = io.prebindgen.covertest.esc_pkg.Esc_Probe(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.esc_pkg.Cov_Native.drop_BulkHandle_393b82dfa5eaa2d5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

private fun __pb_call_bulk_handle_value_4d14e8e3b89bd1bd_default_1(): io.prebindgen.covertest.esc_pkg.JniErrorHandler<Long> = io.prebindgen.covertest.esc_pkg.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_bulk_handle_value_4d14e8e3b89bd1bd(`value`: io.prebindgen.covertest.esc_pkg.Esc_Probe, onError: io.prebindgen.covertest.esc_pkg.JniErrorHandler<Long>): Long = run {
    val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.esc_pkg.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.esc_pkg.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.esc_pkg.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.esc_pkg.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.esc_pkg.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.esc_pkg.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.esc_pkg.Cov_Native.call_bulk_handle_value_4d14e8e3b89bd1bd(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.esc_pkg.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.perftest.labelled

public data class LabelledPayload(
    public val id: kotlin.Long,
    public val seq: kotlin.Int,
    public val `value`: kotlin.Double,
    public val flag: kotlin.Boolean,
    public val label: kotlin.String?
) {

    public fun labelLen(onError: io.prebindgen.perftest.JniErrorHandler<Long?> = __pb_call_labelled_payload_label_len_833a8ddd6778f33d_default_1()): Long? = __pb_call_labelled_payload_label_len_833a8ddd6778f33d(this, onError)
}

private fun __pb_call_labelled_payload_label_len_833a8ddd6778f33d_default_1(): io.prebindgen.perftest.JniErrorHandler<Long?> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_labelled_payload_label_len_833a8ddd6778f33d(p: io.prebindgen.perftest.labelled.LabelledPayload, onError: io.prebindgen.perftest.JniErrorHandler<Long?>): Long? = run {
    val returnCapture = io.prebindgen.perftest.Return_Int_Long2_ErrorEmpty_62eb913ef507b63c.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { p.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { p.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { p.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (p.label != null) requireNotNull(requireNotNull(p.label)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_payload_label_len_833a8ddd6778f33d(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

if (returnCapture.s0 == 1) returnCapture.s1 else null
    } finally { returnCapture.release() }
}

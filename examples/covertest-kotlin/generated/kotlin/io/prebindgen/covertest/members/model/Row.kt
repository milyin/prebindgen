@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.members.model

public interface RowApi {
    public val io: kotlin.Long
    public val tag: kotlin.ByteArray
    public fun offset(offset: Long, onError: io.prebindgen.covertest.members.JniErrorHandler<Long> = __pb_call_row_offset_52792c96363e763a_default_2()): Long
}

public data class Row(
    public override val io: kotlin.Long,
    public override val tag: kotlin.ByteArray
) : RowApi {
    override fun equals(other: kotlin.Any?): kotlin.Boolean =
        this === other || (other is Row &&
            this.io == other.io &&
            this.tag.contentEquals(other.tag))
    override fun hashCode(): kotlin.Int = 31 * (this.io.hashCode()) + this.tag.contentHashCode()
    override fun toString(): kotlin.String = "Row(io=${this.io}, tag=${this.tag.contentToString()})"

    public override fun offset(offset: Long, onError: io.prebindgen.covertest.members.JniErrorHandler<Long>): Long = __pb_call_row_offset_52792c96363e763a(offset, this, onError)

    public companion object {
        public fun fromText(`value`: String, tag: ByteArray, onError: io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Row> = __pb_call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7_default_2()): io.prebindgen.covertest.members.model.Row = __pb_call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7(`value`, tag, onError)
    }
}

private fun __pb_call_row_offset_52792c96363e763a_default_2(): io.prebindgen.covertest.members.JniErrorHandler<Long> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_row_offset_52792c96363e763a(offset: Long, row: io.prebindgen.covertest.members.model.Row, onError: io.prebindgen.covertest.members.JniErrorHandler<Long>): Long = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { offset } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { row.io } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { row.tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_row_offset_52792c96363e763a(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

private fun __pb_call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7_default_2(): io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Row> = io.prebindgen.covertest.members.JniErrorHandler { message -> throw IllegalArgumentException(message) }

private fun __pb_call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7(`value`: String, tag: ByteArray, onError: io.prebindgen.covertest.members.JniErrorHandler<io.prebindgen.covertest.members.model.Row>): io.prebindgen.covertest.members.model.Row = run {
    val returnCapture = io.prebindgen.covertest.members.Return_Long_ByteArray2_ErrorEmpty_ba4ae63caa9287c1.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.members.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.members.JNINative.call_binding_row_new_2669baeff4262c91_7ccce29cb494d3a7(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.members.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.members.model.Row(returnCapture.s0, returnCapture.s1 as ByteArray)
    } finally { returnCapture.release() }
}

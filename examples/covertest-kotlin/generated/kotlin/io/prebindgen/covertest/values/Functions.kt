@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.values

public fun dataPrimitivesEcho(valueVariant: Int, valueVariant0: io.prebindgen.covertest.values.DataPrimitives?, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.values.DataPrimitives> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.values.DataPrimitives = run {
    val returnCapture = io.prebindgen.covertest.Return_Byte_Short_Int16_ErrorEmpty_4320f95dddb29024.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { valueVariant } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (valueVariant == 0) requireNotNull(valueVariant0).i8v else 0.toByte() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (valueVariant == 0) requireNotNull(valueVariant0).i16v else 0.toShort() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (valueVariant == 0) requireNotNull(valueVariant0).i32v else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (valueVariant == 0) requireNotNull(valueVariant0).i64v else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (valueVariant == 0) if (valueVariant == 0) requireNotNull(requireNotNull(valueVariant0).i128v).toByteArray() else null else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (valueVariant == 0) requireNotNull(valueVariant0).isizev else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { if (valueVariant == 0) requireNotNull(valueVariant0).u8v else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (valueVariant == 0) requireNotNull(valueVariant0).u16v else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { if (valueVariant == 0) requireNotNull(valueVariant0).u32v else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (valueVariant == 0) requireNotNull(valueVariant0).u64v.toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (valueVariant == 0) if (valueVariant == 0) requireNotNull(requireNotNull(valueVariant0).u128v).toByteArray() else null else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { if (valueVariant == 0) requireNotNull(valueVariant0).usizev.toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument13 = try { if (valueVariant == 0) requireNotNull(valueVariant0).f32v else 0.0f } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument14 = try { if (valueVariant == 0) requireNotNull(valueVariant0).f64v else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument15 = try { if (valueVariant == 0) requireNotNull(valueVariant0).boolv else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument16 = try { if (valueVariant == 0) requireNotNull(valueVariant0).charv else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument17 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_primitives_echo_c1f83db309ac8aab(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12, nativeArgument13, nativeArgument14, nativeArgument15, nativeArgument16, nativeArgument17) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.values.DataPrimitives(returnCapture.s0, returnCapture.s1, returnCapture.s2, returnCapture.s3, java.math.BigInteger(returnCapture.s4 as ByteArray), returnCapture.s5, returnCapture.s6, returnCapture.s7, returnCapture.s8, (returnCapture.s9).toULong(), java.math.BigInteger(1, returnCapture.s10 as ByteArray), (returnCapture.s11).toULong(), returnCapture.s12, returnCapture.s13, returnCapture.s14, returnCapture.s15)
    } finally { returnCapture.release() }
}

public fun dataPrimitivesZero(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.values.DataPrimitives> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.values.DataPrimitives = run {
    val returnCapture = io.prebindgen.covertest.Return_Byte_Short_Int16_ErrorEmpty_4320f95dddb29024.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_primitives_zero_52866d71f82311ff(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.values.DataPrimitives(returnCapture.s0, returnCapture.s1, returnCapture.s2, returnCapture.s3, java.math.BigInteger(returnCapture.s4 as ByteArray), returnCapture.s5, returnCapture.s6, returnCapture.s7, returnCapture.s8, (returnCapture.s9).toULong(), java.math.BigInteger(1, returnCapture.s10 as ByteArray), (returnCapture.s11).toULong(), returnCapture.s12, returnCapture.s13, returnCapture.s14, returnCapture.s15)
    } finally { returnCapture.release() }
}

public fun dataEnvelopeEcho(`value`: io.prebindgen.covertest.values.Envelope, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.values.Envelope> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.values.Envelope = run {
    val p0_w2_elements = try { if (true) `value`.blob.chunks?.toList()?.let { p0_w2_snapshot -> kotlin.Array<kotlin.Any?>(p0_w2_snapshot.size) { p0_w2_index -> val p0_w6 = p0_w2_snapshot[p0_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.label } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.blob.stamp.secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.blob.stamp.nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { `value`.blob.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { p0_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { `value`.unsigned.byte } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { `value`.unsigned.short } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { `value`.unsigned.int } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { `value`.unsigned.long.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { (if (`value`.unsigned.maybe_long != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (`value`.unsigned.maybe_long != null) requireNotNull(`value`.unsigned.maybe_long).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { `value`.enabled } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { `value`.code } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument13 = try { `value`.signed.toByteArray() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument14 = try { `value`.wide.toByteArray() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument15 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_envelope_echo_3968cde0709118c6(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12, nativeArgument13, nativeArgument14, nativeArgument15) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg1_g0_g2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
outputg1_g0_g2_g0_list = kotlin.collections.ArrayList((returnCapture.s4 as kotlin.Array<*>).size)
for (outputg1_g0_g2_g0_index in (returnCapture.s4 as kotlin.Array<*>).indices) {
val outputg1_g0_g2_g0__row = (returnCapture.s4 as kotlin.Array<*>)[outputg1_g0_g2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg1_g0_g2_g0_list.add(outputg1_g0_g2_g0__row.c0 as ByteArray)
}
            if (returnCapture.s9 == 1) {
            }

io.prebindgen.covertest.values.Envelope(returnCapture.s0 as String, io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s1, returnCapture.s2), returnCapture.s3 as ByteArray, requireNotNull(outputg1_g0_g2_g0_list)), io.prebindgen.covertest.model.Unsigned(returnCapture.s5, returnCapture.s6, returnCapture.s7, (returnCapture.s8).toULong(), if (returnCapture.s9 == 1) (returnCapture.s10).toULong() else null), returnCapture.s11, returnCapture.s12, java.math.BigInteger(returnCapture.s13 as ByteArray), java.math.BigInteger(1, returnCapture.s14 as ByteArray))
    } finally { returnCapture.release() }
}

public fun dataWithStorage(storage: io.prebindgen.covertest.Storage, `value`: io.prebindgen.covertest.values.Envelope, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.Storage> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.Storage = run {
    val p1_w2_elements = try { if (true) `value`.blob.chunks?.toList()?.let { p1_w2_snapshot -> kotlin.Array<kotlin.Any?>(p1_w2_snapshot.size) { p1_w2_index -> val p1_w6 = p1_w2_snapshot[p1_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p1_w6 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { storage } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { val ownership = LongArray(1) { -1L }
        try { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.label } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.blob.stamp.secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { `value`.blob.stamp.nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { `value`.blob.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { p1_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { `value`.unsigned.byte } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { `value`.unsigned.short } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { `value`.unsigned.int } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { `value`.unsigned.long.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { (if (`value`.unsigned.maybe_long != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (`value`.unsigned.maybe_long != null) requireNotNull(`value`.unsigned.maybe_long).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { `value`.enabled } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument13 = try { `value`.code } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument14 = try { `value`.signed.toByteArray() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument15 = try { `value`.wide.toByteArray() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument16 = try { ownership } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument17 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_with_storage_ba1c94c812ca7dc1(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12, nativeArgument13, nativeArgument14, nativeArgument15, nativeArgument16, nativeArgument17) } } finally { if (ownership[0] >= 0L) { val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { it.markConsumed() }; __pb_handle0?.let { __pb_consume(it) } } else { var remaining = -1L - ownership[0]; val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { handle -> if (remaining > 0L) { handle.markConsumed(); remaining-- } }; __pb_handle0?.let { __pb_consume(it) } } } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.Storage? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Storage_9651261943550368(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.Storage? = null
        try {
            output0 = io.prebindgen.covertest.Storage(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Storage_9651261943550368(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun dataEnvelopeConstructed(`value`: io.prebindgen.covertest.model.BlobValue, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.values.Envelope> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.values.Envelope = run {
    val p0_w3_elements = try { if (true) `value`.chunks?.toList()?.let { p0_w3_snapshot -> kotlin.Array<kotlin.Any?>(p0_w3_snapshot.size) { p0_w3_index -> val p0_w7 = p0_w3_snapshot[p0_w3_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w7 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.stamp.secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.stamp.nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { p0_w3_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_envelope_constructed_dab47fa5443a2b68(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg1_g0_g2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
outputg1_g0_g2_g0_list = kotlin.collections.ArrayList((returnCapture.s4 as kotlin.Array<*>).size)
for (outputg1_g0_g2_g0_index in (returnCapture.s4 as kotlin.Array<*>).indices) {
val outputg1_g0_g2_g0__row = (returnCapture.s4 as kotlin.Array<*>)[outputg1_g0_g2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg1_g0_g2_g0_list.add(outputg1_g0_g2_g0__row.c0 as ByteArray)
}
            if (returnCapture.s9 == 1) {
            }

io.prebindgen.covertest.values.Envelope(returnCapture.s0 as String, io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s1, returnCapture.s2), returnCapture.s3 as ByteArray, requireNotNull(outputg1_g0_g2_g0_list)), io.prebindgen.covertest.model.Unsigned(returnCapture.s5, returnCapture.s6, returnCapture.s7, (returnCapture.s8).toULong(), if (returnCapture.s9 == 1) (returnCapture.s10).toULong() else null), returnCapture.s11, returnCapture.s12, java.math.BigInteger(returnCapture.s13 as ByteArray), java.math.BigInteger(1, returnCapture.s14 as ByteArray))
    } finally { returnCapture.release() }
}

public fun dataFloatsEcho(`value`: io.prebindgen.covertest.values.DataFloats, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.values.DataFloats> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.values.DataFloats = run {
    val returnCapture = io.prebindgen.covertest.Return_ByteArray_Float_Double3_ErrorEmpty_796e683dacd5930a.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.bytes } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.f } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.d } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_data_floats_echo_cfa4c7cc9e4653c8(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    io.prebindgen.covertest.values.DataFloats(returnCapture.s0 as ByteArray, returnCapture.s1, returnCapture.s2)
    } finally { returnCapture.release() }
}

public fun blobValueSelected(valueVariant: Int, valueVariant0: io.prebindgen.covertest.model.BlobValue?, valueVariant1Secs: Long, valueVariant1Id: ByteArray?, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.BlobValue> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.BlobValue = run {
    val p0_w4_elements = try { if (valueVariant == 0) io.prebindgen.covertest.InputValidation.value { requireNotNull(valueVariant0) }.chunks?.toList()?.let { p0_w4_snapshot -> kotlin.Array<kotlin.Any?>(p0_w4_snapshot.size) { p0_w4_index -> val p0_w8 = p0_w4_snapshot[p0_w4_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w8 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Long_Long_ByteArray4_ErrorEmpty_5366186af5f50096.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { valueVariant } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (valueVariant == 0) if (valueVariant == 0) requireNotNull(requireNotNull(valueVariant0).stamp).secs else 0L else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (valueVariant == 0) if (valueVariant == 0) requireNotNull(requireNotNull(valueVariant0).stamp).nanos else 0L else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (valueVariant == 0) requireNotNull(valueVariant0).id else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (valueVariant == 0) p0_w4_elements else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { valueVariant1Secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { valueVariant1Id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_blob_value_selected_bb0c7d8f79d57c4b(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
outputg2_g0_list = kotlin.collections.ArrayList((returnCapture.s3 as kotlin.Array<*>).size)
for (outputg2_g0_index in (returnCapture.s3 as kotlin.Array<*>).indices) {
val outputg2_g0__row = (returnCapture.s3 as kotlin.Array<*>)[outputg2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg2_g0_list.add(outputg2_g0__row.c0 as ByteArray)
}

io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s0, returnCapture.s1), returnCapture.s2 as ByteArray, requireNotNull(outputg2_g0_list))
    } finally { returnCapture.release() }
}

public fun <R> blobValueViews(`value`: io.prebindgen.covertest.model.BlobValue, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.model.BlobValue, io.prebindgen.covertest.model.BlobValue, io.prebindgen.covertest.model.BlobValue) -> R): R = run {
    val p0_w2_elements = try { if (true) `value`.chunks?.toList()?.let { p0_w2_snapshot -> kotlin.Array<kotlin.Any?>(p0_w2_snapshot.size) { p0_w2_index -> val p0_w6 = p0_w2_snapshot[p0_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.stamp.secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.stamp.nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { p0_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_blob_value_views_9983ceb667085a50(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg0_g2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
var outputg1_g2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
var outputg2_g0_g2_g0_list: kotlin.collections.MutableList<ByteArray>? = null
outputg0_g2_g0_list = kotlin.collections.ArrayList((returnCapture.s3 as kotlin.Array<*>).size)
for (outputg0_g2_g0_index in (returnCapture.s3 as kotlin.Array<*>).indices) {
val outputg0_g2_g0__row = (returnCapture.s3 as kotlin.Array<*>)[outputg0_g2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg0_g2_g0_list.add(outputg0_g2_g0__row.c0 as ByteArray)
}
outputg1_g2_g0_list = kotlin.collections.ArrayList((returnCapture.s7 as kotlin.Array<*>).size)
for (outputg1_g2_g0_index in (returnCapture.s7 as kotlin.Array<*>).indices) {
val outputg1_g2_g0__row = (returnCapture.s7 as kotlin.Array<*>)[outputg1_g2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg1_g2_g0_list.add(outputg1_g2_g0__row.c0 as ByteArray)
}
outputg2_g0_g2_g0_list = kotlin.collections.ArrayList((returnCapture.s11 as kotlin.Array<*>).size)
for (outputg2_g0_g2_g0_index in (returnCapture.s11 as kotlin.Array<*>).indices) {
val outputg2_g0_g2_g0__row = (returnCapture.s11 as kotlin.Array<*>)[outputg2_g0_g2_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg2_g0_g2_g0_list.add(outputg2_g0_g2_g0__row.c0 as ByteArray)
}

build(io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s0, returnCapture.s1), returnCapture.s2 as ByteArray, requireNotNull(outputg0_g2_g0_list)), io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s4, returnCapture.s5), returnCapture.s6 as ByteArray, requireNotNull(outputg1_g2_g0_list)), io.prebindgen.covertest.model.BlobValue(io.prebindgen.covertest.model.Stamp(returnCapture.s8, returnCapture.s9), returnCapture.s10 as ByteArray, requireNotNull(outputg2_g0_g2_g0_list)))
    } finally { returnCapture.release() }
}

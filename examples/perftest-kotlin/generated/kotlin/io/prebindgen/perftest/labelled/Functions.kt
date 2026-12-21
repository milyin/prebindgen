@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.perftest.labelled

public fun storageNew(onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.labelled.LabelledStorage> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.labelled.LabelledStorage = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_new_c52c85b24869dc43(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.labelled.LabelledStorage? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledStorage_3ad31ad267509dc5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.labelled.LabelledStorage? = null
        try {
            output0 = io.prebindgen.perftest.labelled.LabelledStorage(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledStorage_3ad31ad267509dc5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun storagePutByTake(s: io.prebindgen.perftest.labelled.LabelledStorage, payload: io.prebindgen.perftest.labelled.LabelledPayload, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (payload.label != null) requireNotNull(requireNotNull(payload.label)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_put_by_take_6addd7c6a396ddbb(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storagePutByRead(s: io.prebindgen.perftest.labelled.LabelledStorage, payload: io.prebindgen.perftest.labelled.LabelledPayload, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (payload.label != null) requireNotNull(requireNotNull(payload.label)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_put_by_read_081e4f43a32d306f(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storagePutSlice(s: io.prebindgen.perftest.labelled.LabelledStorage, payloads: kotlin.collections.List<io.prebindgen.perftest.labelled.LabelledPayload>, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val p1_w3_elements = try { if (true) payloads?.toList() else null } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
val p1_w1_writer_state = try { if (true) run { val p1_w1_writer = io.prebindgen.perftest.BulkWriter.forRows(io.prebindgen.perftest.BulkLayouts.r5368cecd8a9ce035.size, (p1_w3_elements)?.size ?: 0, io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61)
val p1_w3_bulkList = io.prebindgen.perftest.InputValidation.value { p1_w3_elements }
if (p1_w3_bulkList == null) { p1_w1_writer.absent((0) + io.prebindgen.perftest.BulkLayouts.r5368cecd8a9ce035.offsets[0]) } else {
val p1_w3_bulkStart = p1_w1_writer.rows(p1_w3_bulkList.size, io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61)
p1_w1_writer.range((0) + io.prebindgen.perftest.BulkLayouts.r5368cecd8a9ce035.offsets[0], p1_w3_bulkStart, p1_w3_bulkList.size)
var p1_w3_hasText = false
p1_w3_bulkList.forEachIndexed { p1_w3_bulkIndex, p1_w7 ->
p1_w1_writer.long((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[0], io.prebindgen.perftest.InputValidation.value { p1_w7.id })
p1_w1_writer.int((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[1], io.prebindgen.perftest.InputValidation.value { p1_w7.seq })
p1_w1_writer.double((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[2], io.prebindgen.perftest.InputValidation.value { p1_w7.`value` })
p1_w1_writer.byte((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[3], (if (io.prebindgen.perftest.InputValidation.value { p1_w7.flag }) 1 else 0).toByte())
p1_w1_writer.int((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[4], io.prebindgen.perftest.InputValidation.value { (if (p1_w7.label != null) 1 else 0) })
if (((if (p1_w7.label != null) 1 else 0)) == 1) p1_w3_hasText = true
}
if (p1_w3_hasText) p1_w3_bulkList.forEachIndexed { p1_w3_bulkIndex, p1_w7 ->
if (((if (p1_w7.label != null) 1 else 0)) == 1) {
p1_w1_writer.text((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[5], io.prebindgen.perftest.InputValidation.value { if (p1_w7.label != null) requireNotNull(p1_w7.label) else null })
}
}
}

p1_w1_writer } else null } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { p1_w1_writer_state?.array } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { p1_w1_writer_state?.length ?: 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_put_slice_80045d16fb6b2c09(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storageGet(s: io.prebindgen.perftest.labelled.LabelledStorage, onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.labelled.LabelledPayload?> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.labelled.LabelledPayload? = run {
    val returnCapture = io.prebindgen.perftest.Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_get_84d96ed809ad33ab(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            if (returnCapture.s5 != null) {
            }
            }

if (returnCapture.s0 == 1) io.prebindgen.perftest.labelled.LabelledPayload(returnCapture.s1, returnCapture.s2, returnCapture.s3, returnCapture.s4, if (returnCapture.s5 != null) returnCapture.s5 as String else null) else null
    } finally { returnCapture.release() }
}

public fun storageGetVec(s: io.prebindgen.perftest.labelled.LabelledStorage, onError: io.prebindgen.perftest.JniErrorHandler<kotlin.collections.List<io.prebindgen.perftest.labelled.LabelledPayload>?> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<io.prebindgen.perftest.labelled.LabelledPayload>? = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_get_vec_30f2c7af991c197f(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.perftest.BulkReader? = null
var outputbulkRange: io.prebindgen.perftest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<io.prebindgen.perftest.labelled.LabelledPayload>? = null
            if (nativeResult != null) {
outputbulkReader = io.prebindgen.perftest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.perftest.BulkLayouts.r5368cecd8a9ce035.offsets[0])) as io.prebindgen.perftest.BulkRange?), io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size

            if ((requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[4])) == 1) {
            }

outputbulkList!!.add(io.prebindgen.perftest.labelled.LabelledPayload((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[0])) as Long, (requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[1])) as Int, (requireNotNull(outputbulkReader).double((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[2])) as Double, ((requireNotNull(outputbulkReader).byte((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[3]).toInt() != 0)) as Boolean, if ((requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[4])) == 1) (requireNotNull(outputbulkReader).text((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[5])) as String else null))
}
            }

if (nativeResult != null) requireNotNull(outputbulkList) else null
    } finally { returnCapture.release() }
}

public fun storageLabels(s: io.prebindgen.perftest.labelled.LabelledStorage, onError: io.prebindgen.perftest.JniErrorHandler<kotlin.collections.List<String>> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<String> = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_labels_4428e6bfa4f3b950(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.perftest.BulkReader? = null
var outputbulkRange: io.prebindgen.perftest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<String>? = null
outputbulkReader = io.prebindgen.perftest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.perftest.BulkLayouts.r79427dd643a1b061.offsets[0])) as io.prebindgen.perftest.BulkRange?), io.prebindgen.perftest.BulkLayouts.r963ae3ba49e0cb2b.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.perftest.BulkLayouts.r963ae3ba49e0cb2b.size


outputbulkList!!.add((requireNotNull(outputbulkReader).text((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r963ae3ba49e0cb2b.offsets[0])) as String)
}

requireNotNull(outputbulkList)
    } finally { returnCapture.release() }
}

public fun storagePutOpt(s: io.prebindgen.perftest.labelled.LabelledStorage, p: io.prebindgen.perftest.labelled.LabelledPayload?, onError: io.prebindgen.perftest.JniErrorHandler<Boolean> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Boolean = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { (if (p != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (p != null) requireNotNull(p).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (p != null) requireNotNull(p).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (p != null) requireNotNull(p).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (p != null) requireNotNull(p).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (p != null) if (requireNotNull(p).label != null) requireNotNull(requireNotNull(requireNotNull(p).label)) { "invalid option payload" } else null else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_put_opt_edf8f581428e2ccb(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun payloadHandlerNew(f: io.prebindgen.perftest.labelled.LabelledPayloadCallback, onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.labelled.LabelledPayloadHandler> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.labelled.LabelledPayloadHandler = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Int, raw2: Double, raw3: Boolean, raw4: String?) {
        var callbackCleanupFailure: Throwable? = null
        lateinit var callbackArgument0_0: io.prebindgen.perftest.labelled.LabelledPayload
        try {
            if (raw4 != null) {
            }
            callbackArgument0_0 = io.prebindgen.perftest.labelled.LabelledPayload(raw0 as Long, raw1 as Int, raw2 as Double, raw3 as Boolean, if (raw4 != null) raw4 as String else null)
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_payload_handler_new_c1aa82311837331b(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.labelled.LabelledPayloadHandler? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledPayloadHandler_e8dc1950fce1ddc1(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.labelled.LabelledPayloadHandler? = null
        try {
            output0 = io.prebindgen.perftest.labelled.LabelledPayloadHandler(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledPayloadHandler_e8dc1950fce1ddc1(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun storageCallback(s: io.prebindgen.perftest.labelled.LabelledStorage, handler: io.prebindgen.perftest.labelled.LabelledPayloadHandler, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; val __pb_handle1: io.prebindgen.perftest.NativeHandle? = try { handler } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0, __pb_handle1) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { __pb_handle1?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_callback_d06e0b81f5e3e10a(nativeArgument0, nativeArgument1, nativeArgument2) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun payloadVecHandlerNew(f: io.prebindgen.perftest.LabelledPayloadListCallback, onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.labelled.LabelledPayloadVecHandler> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.labelled.LabelledPayloadVecHandler = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: ByteArray?) {
        var callbackCleanupFailure: Throwable? = null
var callbackOutput0_bulkReader: io.prebindgen.perftest.BulkReader? = null
var callbackOutput0_bulkRange: io.prebindgen.perftest.BulkRange? = null
var callbackOutput0_bulkList: kotlin.collections.MutableList<io.prebindgen.perftest.labelled.LabelledPayload>? = null
        lateinit var callbackArgument0_0: kotlin.collections.List<io.prebindgen.perftest.labelled.LabelledPayload>
        try {
callbackOutput0_bulkReader = io.prebindgen.perftest.BulkReader(raw0 as ByteArray)
callbackOutput0_bulkRange = requireNotNull(callbackOutput0_bulkReader).rows(((requireNotNull(callbackOutput0_bulkReader).range((0) + io.prebindgen.perftest.BulkLayouts.r5368cecd8a9ce035.offsets[0])) as io.prebindgen.perftest.BulkRange?), io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size)
callbackOutput0_bulkList = kotlin.collections.ArrayList(callbackOutput0_bulkRange!!.length)
for (callbackOutput0_bulkIndex in 0 until callbackOutput0_bulkRange!!.length) {
val callbackOutput0_bulkBase = callbackOutput0_bulkRange!!.offset + callbackOutput0_bulkIndex * io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.size

            if ((requireNotNull(callbackOutput0_bulkReader).int((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[4])) == 1) {
            }

callbackOutput0_bulkList!!.add(io.prebindgen.perftest.labelled.LabelledPayload((requireNotNull(callbackOutput0_bulkReader).long((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[0])) as Long, (requireNotNull(callbackOutput0_bulkReader).int((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[1])) as Int, (requireNotNull(callbackOutput0_bulkReader).double((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[2])) as Double, ((requireNotNull(callbackOutput0_bulkReader).byte((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[3]).toInt() != 0)) as Boolean, if ((requireNotNull(callbackOutput0_bulkReader).int((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[4])) == 1) (requireNotNull(callbackOutput0_bulkReader).text((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r6d8fe0e27c2ccf61.offsets[5])) as String else null))
}
            callbackArgument0_0 = requireNotNull(callbackOutput0_bulkList)
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_payload_vec_handler_new_c2268a9ac5cac9be(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.labelled.LabelledPayloadVecHandler? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledPayloadVecHandler_68a8fdbbd22d5995(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.labelled.LabelledPayloadVecHandler? = null
        try {
            output0 = io.prebindgen.perftest.labelled.LabelledPayloadVecHandler(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_LabelledPayloadVecHandler_68a8fdbbd22d5995(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun storageCallbackVec(s: io.prebindgen.perftest.labelled.LabelledStorage, handler: io.prebindgen.perftest.labelled.LabelledPayloadVecHandler, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; val __pb_handle1: io.prebindgen.perftest.NativeHandle? = try { handler } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0, __pb_handle1) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { __pb_handle1?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_labelled_storage_callback_vec_0dea659162c6fb9c(nativeArgument0, nativeArgument1, nativeArgument2) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.perftest.storage

public fun storageNew(onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.Storage> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.Storage = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_new_a15b46920214a065(nativeArgument0) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.Storage? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_Storage_9651261943550368(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.Storage? = null
        try {
            output0 = io.prebindgen.perftest.Storage(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_Storage_9651261943550368(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> storageGet(s: io.prebindgen.perftest.Storage, onError: io.prebindgen.perftest.JniErrorHandler<R> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Long?, Int?, Double?, Boolean?) -> R): R = run {
    val returnCapture = io.prebindgen.perftest.Return_Int_Long_Int5_ErrorEmpty_1e88956ed04b15f0.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_get_b38090762950a015(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

build(if (returnCapture.s0 == 1) returnCapture.s1 else null, if (returnCapture.s0 == 1) returnCapture.s2 else null, if (returnCapture.s0 == 1) returnCapture.s3 else null, if (returnCapture.s0 == 1) returnCapture.s4 else null)
    } finally { returnCapture.release() }
}

public fun payloadHandlerNew(f: io.prebindgen.perftest.PayloadCallback, onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.PayloadHandler> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.PayloadHandler = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Int, raw2: Double, raw3: Boolean) {
        var callbackCleanupFailure: Throwable? = null
        var callbackArgument0_0: Long = 0L
        var callbackArgument0_1: Int = 0
        var callbackArgument0_2: Double = 0.0
        var callbackArgument0_3: Boolean = false
        try {
            callbackArgument0_0 = raw0 as Long
            callbackArgument0_1 = raw1 as Int
            callbackArgument0_2 = raw2 as Double
            callbackArgument0_3 = raw3 as Boolean
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_payload_handler_new_8f0187f8ce08f8e1(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.PayloadHandler? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_PayloadHandler_8f188783a3c63cb5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.PayloadHandler? = null
        try {
            output0 = io.prebindgen.perftest.PayloadHandler(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_PayloadHandler_8f188783a3c63cb5(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun storageCallback(s: io.prebindgen.perftest.Storage, handler: io.prebindgen.perftest.PayloadHandler, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; val __pb_handle1: io.prebindgen.perftest.NativeHandle? = try { handler } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0, __pb_handle1) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { __pb_handle1?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_callback_43051aaafb4e1514(nativeArgument0, nativeArgument1, nativeArgument2) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun payloadVecHandlerNew(f: io.prebindgen.perftest.PayloadListCallback, onError: io.prebindgen.perftest.JniErrorHandler<io.prebindgen.perftest.PayloadVecHandler> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.perftest.PayloadVecHandler = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: ByteArray?) {
        var callbackCleanupFailure: Throwable? = null
var callbackOutput0_bulkReader: io.prebindgen.perftest.BulkReader? = null
var callbackOutput0_bulkRange: io.prebindgen.perftest.BulkRange? = null
var callbackOutput0_bulkList: kotlin.collections.MutableList<io.prebindgen.perftest.Payload>? = null
        lateinit var callbackArgument0_0: kotlin.collections.List<io.prebindgen.perftest.Payload>
        try {
callbackOutput0_bulkReader = io.prebindgen.perftest.BulkReader(raw0 as ByteArray)
callbackOutput0_bulkRange = requireNotNull(callbackOutput0_bulkReader).rows(((requireNotNull(callbackOutput0_bulkReader).range((0) + io.prebindgen.perftest.BulkLayouts.r112cc4c6f3f785e3.offsets[0])) as io.prebindgen.perftest.BulkRange?), io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size)
callbackOutput0_bulkList = kotlin.collections.ArrayList(callbackOutput0_bulkRange!!.length)
for (callbackOutput0_bulkIndex in 0 until callbackOutput0_bulkRange!!.length) {
val callbackOutput0_bulkBase = callbackOutput0_bulkRange!!.offset + callbackOutput0_bulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size


callbackOutput0_bulkList!!.add(io.prebindgen.perftest.Payload((requireNotNull(callbackOutput0_bulkReader).long((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[0])) as Long, (requireNotNull(callbackOutput0_bulkReader).int((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[1])) as Int, (requireNotNull(callbackOutput0_bulkReader).double((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[2])) as Double, ((requireNotNull(callbackOutput0_bulkReader).byte((callbackOutput0_bulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[3]).toInt() != 0)) as Boolean))
}
            callbackArgument0_0 = requireNotNull(callbackOutput0_bulkList)
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_payload_vec_handler_new_f56caadbd369b5e0(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.perftest.PayloadVecHandler? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_PayloadVecHandler_f1e2cc74851fd7f9(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.perftest.PayloadVecHandler? = null
        try {
            output0 = io.prebindgen.perftest.PayloadVecHandler(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.perftest.JNINative.drop_PayloadVecHandler_f1e2cc74851fd7f9(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun storageCallbackVec(s: io.prebindgen.perftest.Storage, handler: io.prebindgen.perftest.PayloadVecHandler, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; val __pb_handle1: io.prebindgen.perftest.NativeHandle? = try { handler } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0, __pb_handle1) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { __pb_handle1?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_callback_vec_e53133937e7b5b7f(nativeArgument0, nativeArgument1, nativeArgument2) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storagePutByTake(s: io.prebindgen.perftest.Storage, payload: io.prebindgen.perftest.Payload, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_put_by_take_b2b6012205db749f(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storagePutByRead(s: io.prebindgen.perftest.Storage, payload: io.prebindgen.perftest.Payload, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_put_by_read_715ed235aa18b099(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storagePutSlice(s: io.prebindgen.perftest.Storage, payloads: kotlin.collections.List<io.prebindgen.perftest.Payload>, onError: io.prebindgen.perftest.JniErrorHandler<Unit> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val p1_w3_elements = try { if (true) payloads?.toList() else null } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
val p1_w1_writer_state = try { if (true) run { val p1_w1_writer = io.prebindgen.perftest.BulkWriter.forRows(io.prebindgen.perftest.BulkLayouts.r112cc4c6f3f785e3.size, (p1_w3_elements)?.size ?: 0, io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd)
val p1_w3_bulkList = io.prebindgen.perftest.InputValidation.value { p1_w3_elements }
if (p1_w3_bulkList == null) { p1_w1_writer.absent((0) + io.prebindgen.perftest.BulkLayouts.r112cc4c6f3f785e3.offsets[0]) } else {
val p1_w3_bulkStart = p1_w1_writer.rows(p1_w3_bulkList.size, io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd)
p1_w1_writer.range((0) + io.prebindgen.perftest.BulkLayouts.r112cc4c6f3f785e3.offsets[0], p1_w3_bulkStart, p1_w3_bulkList.size)
p1_w3_bulkList.forEachIndexed { p1_w3_bulkIndex, p1_w7 ->
p1_w1_writer.long((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[0], io.prebindgen.perftest.InputValidation.value { p1_w7.id })
p1_w1_writer.int((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[1], io.prebindgen.perftest.InputValidation.value { p1_w7.seq })
p1_w1_writer.double((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[2], io.prebindgen.perftest.InputValidation.value { p1_w7.`value` })
p1_w1_writer.byte((p1_w3_bulkStart + p1_w3_bulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[3], (if (io.prebindgen.perftest.InputValidation.value { p1_w7.flag }) 1 else 0).toByte())
}
}

p1_w1_writer } else null } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { p1_w1_writer_state?.array } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { p1_w1_writer_state?.length ?: 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_put_slice_2321b992f47ae6b3(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun storageGetVec(s: io.prebindgen.perftest.Storage, onError: io.prebindgen.perftest.JniErrorHandler<kotlin.collections.List<io.prebindgen.perftest.Payload>?> = io.prebindgen.perftest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<io.prebindgen.perftest.Payload>? = run {
    val returnCapture = io.prebindgen.perftest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.perftest.NativeHandle? = try { s } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.perftest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.perftest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.perftest.JNINative.call_storage_get_vec_41fb29ce4d0d84db(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.perftest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.perftest.BulkReader? = null
var outputbulkRange: io.prebindgen.perftest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<io.prebindgen.perftest.Payload>? = null
            if (nativeResult != null) {
outputbulkReader = io.prebindgen.perftest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.perftest.BulkLayouts.r112cc4c6f3f785e3.offsets[0])) as io.prebindgen.perftest.BulkRange?), io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.size


outputbulkList!!.add(io.prebindgen.perftest.Payload((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[0])) as Long, (requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[1])) as Int, (requireNotNull(outputbulkReader).double((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[2])) as Double, ((requireNotNull(outputbulkReader).byte((outputbulkBase) + io.prebindgen.perftest.BulkLayouts.r7bf5c71332a16abd.offsets[3]).toInt() != 0)) as Boolean))
}
            }

if (nativeResult != null) requireNotNull(outputbulkList) else null
    } finally { returnCapture.release() }
}

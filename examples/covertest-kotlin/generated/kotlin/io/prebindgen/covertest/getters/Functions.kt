@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.getters

public fun <R> getterOwnerNew(present: Boolean, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.getters.GetterOwner, Long, String, Long?, String?, io.prebindgen.covertest.getters.GetterDetails?, kotlin.collections.List<io.prebindgen.covertest.getters.GetterDetails>, io.prebindgen.covertest.getters.GetterLeaf) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long_String10_ErrorEmpty_9bb213f8e50528d9.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { present } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_owner_new_9b3691104cf4f094(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
var outputg4_g0_bulkReader: io.prebindgen.covertest.BulkReader? = null
var outputg4_g0_bulkRange: io.prebindgen.covertest.BulkRange? = null
var outputg4_g0_bulkList: kotlin.collections.MutableList<io.prebindgen.covertest.getters.GetterDetails>? = null
        var outputg5_0: io.prebindgen.covertest.getters.GetterLeaf? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg5_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s9) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
var outputg4_g0_bulkReader: io.prebindgen.covertest.BulkReader? = null
var outputg4_g0_bulkRange: io.prebindgen.covertest.BulkRange? = null
var outputg4_g0_bulkList: kotlin.collections.MutableList<io.prebindgen.covertest.getters.GetterDetails>? = null
        var outputg5_0: io.prebindgen.covertest.getters.GetterLeaf? = null
        try {
            outputg0_0 = io.prebindgen.covertest.getters.GetterOwner(returnCapture.s0)
            if (returnCapture.s4 != null) {
            }
            if (returnCapture.s5 == 1) {
            }
outputg4_g0_bulkReader = io.prebindgen.covertest.BulkReader(returnCapture.s8 as ByteArray)
outputg4_g0_bulkRange = requireNotNull(outputg4_g0_bulkReader).rows(((requireNotNull(outputg4_g0_bulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.ra5f90e11a63369ed.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.size)
outputg4_g0_bulkList = kotlin.collections.ArrayList(outputg4_g0_bulkRange!!.length)
for (outputg4_g0_bulkIndex in 0 until outputg4_g0_bulkRange!!.length) {
val outputg4_g0_bulkBase = outputg4_g0_bulkRange!!.offset + outputg4_g0_bulkIndex * io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.size


outputg4_g0_bulkList!!.add(io.prebindgen.covertest.getters.GetterDetails((requireNotNull(outputg4_g0_bulkReader).long((outputg4_g0_bulkBase) + io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.offsets[0])) as Long, (requireNotNull(outputg4_g0_bulkReader).text((outputg4_g0_bulkBase) + io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.offsets[1])) as String))
}
            outputg5_0 = io.prebindgen.covertest.getters.GetterLeaf(returnCapture.s9)
            build(requireNotNull(outputg0_0), returnCapture.s1, returnCapture.s2 as String, if (returnCapture.s4 != null) returnCapture.s3 else null, if (returnCapture.s4 != null) returnCapture.s4 as String else null, if (returnCapture.s5 == 1) io.prebindgen.covertest.getters.GetterDetails(returnCapture.s6, returnCapture.s7 as String) else null, requireNotNull(outputg4_g0_bulkList), requireNotNull(outputg5_0))
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg5_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s9) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> getterOwnerFailure(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.getters.GetterOwner, io.prebindgen.covertest.getters.GetterLeaf, String) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long_String3_ErrorEmpty_857937f364385c79.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_owner_failure_983fd2bf1ecc08ff(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
        var outputg1_0: io.prebindgen.covertest.getters.GetterLeaf? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
        var outputg1_0: io.prebindgen.covertest.getters.GetterLeaf? = null
        try {
            outputg0_0 = io.prebindgen.covertest.getters.GetterOwner(returnCapture.s0)
            outputg1_0 = io.prebindgen.covertest.getters.GetterLeaf(returnCapture.s1)
            build(requireNotNull(outputg0_0), requireNotNull(outputg1_0), returnCapture.s2 as String)
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun getterOwnerId(`value`: io.prebindgen.covertest.getters.GetterOwner, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_owner_id_a8c03c5a37bc12c7(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun getterLeafId(`value`: io.prebindgen.covertest.getters.GetterLeaf, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_leaf_id_2fb1e3b5dd3d2d62(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun getterOwnerCowBytes(`value`: io.prebindgen.covertest.getters.GetterOwner, onError: io.prebindgen.covertest.JniErrorHandler<ByteArray> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ByteArray = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_owner_cow_bytes_e6a48530a09963d9(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult as ByteArray
    } finally { returnCapture.release() }
}

public fun getterStaticLeaf(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.getters.GetterLeaf> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.getters.GetterLeaf = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_static_leaf_3de084de8ab56cf6(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.getters.GetterLeaf? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.getters.GetterLeaf? = null
        try {
            output0 = io.prebindgen.covertest.getters.GetterLeaf(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> getterOwnerRead(`value`: io.prebindgen.covertest.getters.GetterOwner, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Long, String) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_String2_ErrorEmpty_1b009765d5d6eed0.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_owner_read_6853655c2dc05353(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    build(returnCapture.s0, returnCapture.s1 as String)
    } finally { returnCapture.release() }
}

public fun getterCounts(onError: io.prebindgen.covertest.JniErrorHandler<kotlin.collections.List<ULong>> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<ULong> = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_counts_ac432be3e581775f(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.covertest.BulkReader? = null
var outputbulkRange: io.prebindgen.covertest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<ULong>? = null
outputbulkReader = io.prebindgen.covertest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.r17adb965f973536a.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.rb22f8627b4688f66.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.covertest.BulkLayouts.rb22f8627b4688f66.size


outputbulkList!!.add(((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.rb22f8627b4688f66.offsets[0])) as Long).toULong())
}

requireNotNull(outputbulkList)
    } finally { returnCapture.release() }
}

public fun <R> getterTwoClonesNew(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.getters.GetterLeaf, io.prebindgen.covertest.getters.GetterLeaf) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_two_clones_new_c6e10ed44149bf78(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.getters.GetterLeaf? = null
        var outputg0_1: io.prebindgen.covertest.getters.GetterLeaf? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_1; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.getters.GetterLeaf? = null
        var outputg0_1: io.prebindgen.covertest.getters.GetterLeaf? = null
        try {
            outputg0_0 = io.prebindgen.covertest.getters.GetterLeaf(returnCapture.s0)
            outputg0_1 = io.prebindgen.covertest.getters.GetterLeaf(returnCapture.s1)
            build(requireNotNull(outputg0_0), requireNotNull(outputg0_1))
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_1; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> getterFieldsNew(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.getters.GetterOwner, Long, String) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long_String3_ErrorEmpty_857937f364385c79.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_fields_new_6223254642400003(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.getters.GetterOwner? = null
        try {
            outputg0_0 = io.prebindgen.covertest.getters.GetterOwner(returnCapture.s0)
            build(requireNotNull(outputg0_0), returnCapture.s1, returnCapture.s2 as String)
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterOwner_bc1803eb5b8c76ef(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun getterCallback(callback: io.prebindgen.covertest.getters.GetterObserver, present: Boolean, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: String?, raw2: Long, raw3: String?, raw4: Int, raw5: Long, raw6: String?, raw7: ByteArray?, raw8: Long) {
        var callbackCleanupFailure: Throwable? = null
var callbackOutput0_g3_g0_bulkReader: io.prebindgen.covertest.BulkReader? = null
var callbackOutput0_g3_g0_bulkRange: io.prebindgen.covertest.BulkRange? = null
var callbackOutput0_g3_g0_bulkList: kotlin.collections.MutableList<io.prebindgen.covertest.getters.GetterDetails>? = null
        var callbackOutput0_g4_0: io.prebindgen.covertest.getters.GetterLeaf? = null
        var callbackArgument0_0: Long = 0L
        lateinit var callbackArgument0_1: String
        var callbackArgument0_2: Long? = null
        var callbackArgument0_3: String? = null
        var callbackArgument0_4: io.prebindgen.covertest.getters.GetterDetails? = null
        lateinit var callbackArgument0_5: kotlin.collections.List<io.prebindgen.covertest.getters.GetterDetails>
        lateinit var callbackArgument0_6: io.prebindgen.covertest.getters.GetterLeaf
        try {
            if (raw3 != null) {
            }
            if (raw4 == 1) {
            }
callbackOutput0_g3_g0_bulkReader = io.prebindgen.covertest.BulkReader(raw7 as ByteArray)
callbackOutput0_g3_g0_bulkRange = requireNotNull(callbackOutput0_g3_g0_bulkReader).rows(((requireNotNull(callbackOutput0_g3_g0_bulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.ra5f90e11a63369ed.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.size)
callbackOutput0_g3_g0_bulkList = kotlin.collections.ArrayList(callbackOutput0_g3_g0_bulkRange!!.length)
for (callbackOutput0_g3_g0_bulkIndex in 0 until callbackOutput0_g3_g0_bulkRange!!.length) {
val callbackOutput0_g3_g0_bulkBase = callbackOutput0_g3_g0_bulkRange!!.offset + callbackOutput0_g3_g0_bulkIndex * io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.size


callbackOutput0_g3_g0_bulkList!!.add(io.prebindgen.covertest.getters.GetterDetails((requireNotNull(callbackOutput0_g3_g0_bulkReader).long((callbackOutput0_g3_g0_bulkBase) + io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.offsets[0])) as Long, (requireNotNull(callbackOutput0_g3_g0_bulkReader).text((callbackOutput0_g3_g0_bulkBase) + io.prebindgen.covertest.BulkLayouts.r535f9e324da6eaa9.offsets[1])) as String))
}
            callbackOutput0_g4_0 = io.prebindgen.covertest.getters.GetterLeaf(raw8 as Long)
            callbackArgument0_0 = raw0 as Long
            callbackArgument0_1 = raw1 as String
            callbackArgument0_2 = if (raw3 != null) raw2 as Long else null
            callbackArgument0_3 = if (raw3 != null) raw3 as String else null
            callbackArgument0_4 = if (raw4 == 1) io.prebindgen.covertest.getters.GetterDetails(raw5 as Long, raw6 as String) else null
            callbackArgument0_5 = requireNotNull(callbackOutput0_g3_g0_bulkList)
            callbackArgument0_6 = requireNotNull(callbackOutput0_g4_0)
        } catch (failure: Throwable) {
            try { val owner = callbackOutput0_g4_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_GetterLeaf_b28f97ae79569aa8(raw8 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3, callbackArgument0_4, callbackArgument0_5, callbackArgument0_6)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { present } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_getter_callback_261a8655bbbdf16f(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

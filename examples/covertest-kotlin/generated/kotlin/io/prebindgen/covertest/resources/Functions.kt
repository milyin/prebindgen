@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.resources

public fun projectionPairBorrowed(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ProjectionPair> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.ProjectionPair = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_pair_borrowed_bc9032fce77ca56f(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        try {
            outputg0_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s0)
            outputg1_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s1)
            io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(outputg0_0), requireNotNull(outputg1_0))
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun projectionPairOwned(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ProjectionPair> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.ProjectionPair = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_pair_owned_eda94d58bc123b34(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        try {
            outputg0_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s0)
            outputg1_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s1)
            io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(outputg0_0), requireNotNull(outputg1_0))
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun projectionPairCallback(callback: io.prebindgen.covertest.resources.ProjectionPairCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var callbackOutput0_g1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        lateinit var callbackArgument0_0: io.prebindgen.covertest.resources.ProjectionPair
        var callbackFailure: Throwable? = null
        var callbackReady = false
        try {
            try {
            callbackOutput0_g0_0 = io.prebindgen.covertest.resources.ProjectionHandle(raw0 as Long)
            callbackOutput0_g1_0 = io.prebindgen.covertest.resources.ProjectionHandle(raw1 as Long)
            callbackArgument0_0 = io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(callbackOutput0_g0_0), requireNotNull(callbackOutput0_g1_0))
        } catch (failure: Throwable) {
            try { val owner = callbackOutput0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(raw0 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            try { val owner = callbackOutput0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(raw1 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
            callbackReady = true
            callback.run(callbackArgument0_0)
        } catch (failure: Throwable) {
            callbackFailure = failure
            throw failure
        } finally {
            if (callbackReady) {
            try { val owner = callbackOutput0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(raw0 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            try { val owner = callbackOutput0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(raw1 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
                callbackCleanupFailure?.let { cleanup -> if (callbackFailure == null) throw cleanup else if (callbackFailure !== cleanup) callbackFailure.addSuppressed(cleanup) }
            }
        }

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_pair_callback_7a64636be1de6f9f(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun projectionPairMixed(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ProjectionPair> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.ProjectionPair = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_pair_mixed_833184fb3cea18c0(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
             try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        try {
            outputg0_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s0)
            outputg1_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s1)
            io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(outputg0_0), requireNotNull(outputg1_0))
        } catch (failure: Throwable) {
            try { val owner = outputg0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> projectionPairViews(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (io.prebindgen.covertest.resources.ProjectionPair, io.prebindgen.covertest.resources.ProjectionPair) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long_Long4_ErrorEmpty_4a91da1fbd5b4965.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_pair_views_05197d1569e216c6(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_g0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg0_g1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_g0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_g1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
             try { val owner = outputg0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_g0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg0_g1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_g0_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        var outputg1_g1_0: io.prebindgen.covertest.resources.ProjectionHandle? = null
        try {
            outputg0_g0_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s0)
            outputg0_g1_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s1)
            outputg1_g0_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s2)
            outputg1_g1_0 = io.prebindgen.covertest.resources.ProjectionHandle(returnCapture.s3)
            build(io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(outputg0_g0_0), requireNotNull(outputg0_g1_0)), io.prebindgen.covertest.resources.ProjectionPair(requireNotNull(outputg1_g0_0), requireNotNull(outputg1_g1_0)))
        } catch (failure: Throwable) {
            try { val owner = outputg0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s0) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ProjectionHandle_46b41135284839d8(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun projectionClones(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_clones_4cb30df2ddad16fb(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun projectionDrops(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_projection_drops_0b54af22f7d4ea40(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun resourceBundleNew(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ResourceBundle> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.ResourceBundle = run {
    val returnCapture = io.prebindgen.covertest.Return_String_Long_Long7_ErrorEmpty_dca1ad735f69d5d9.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_resource_bundle_new_4c184c76ecdb9bcd(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg2_0: io.prebindgen.covertest.resources.OwnedResource? = null
             try { val owner = outputg1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg2_0: io.prebindgen.covertest.resources.OwnedResource? = null
        try {
            outputg1_g0_g0_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s1)
            outputg1_g0_g1_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s2)
            outputg2_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s3)
            io.prebindgen.covertest.resources.ResourceBundle(returnCapture.s0 as String, io.prebindgen.covertest.resources.ResourcePair(requireNotNull(outputg1_g0_g0_0), requireNotNull(outputg1_g0_g1_0)), requireNotNull(outputg2_0), io.prebindgen.covertest.values.DataFloats(returnCapture.s4 as ByteArray, returnCapture.s5, returnCapture.s6))
        } catch (failure: Throwable) {
            try { val owner = outputg1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun resourceBundleDefault(onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.ResourceBundle> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.ResourceBundle = run {
    val returnCapture = io.prebindgen.covertest.Return_String_Long_Long7_ErrorEmpty_dca1ad735f69d5d9.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_resource_bundle_default_69a6f8678d97e5a4(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg2_0: io.prebindgen.covertest.resources.OwnedResource? = null
             try { val owner = outputg1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg2_0: io.prebindgen.covertest.resources.OwnedResource? = null
        try {
            outputg1_g0_g0_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s1)
            outputg1_g0_g1_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s2)
            outputg2_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s3)
            io.prebindgen.covertest.resources.ResourceBundle(returnCapture.s0 as String, io.prebindgen.covertest.resources.ResourcePair(requireNotNull(outputg1_g0_g0_0), requireNotNull(outputg1_g0_g1_0)), requireNotNull(outputg2_0), io.prebindgen.covertest.values.DataFloats(returnCapture.s4 as ByteArray, returnCapture.s5, returnCapture.s6))
        } catch (failure: Throwable) {
            try { val owner = outputg1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun <R> resourceBundleFields(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (String, io.prebindgen.covertest.resources.ResourcePair, io.prebindgen.covertest.resources.OwnedResource, io.prebindgen.covertest.values.DataFloats) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_String_Long_Long7_ErrorEmpty_dca1ad735f69d5d9.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_resource_bundle_fields_552abfd813e477ad(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_g1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg0_g1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg0_g2_0: io.prebindgen.covertest.resources.OwnedResource? = null
             try { val owner = outputg0_g1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_g1_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg0_g1_g0_g1_0: io.prebindgen.covertest.resources.OwnedResource? = null
        var outputg0_g2_0: io.prebindgen.covertest.resources.OwnedResource? = null
        try {
            outputg0_g1_g0_g0_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s1)
            outputg0_g1_g0_g1_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s2)
            outputg0_g2_0 = io.prebindgen.covertest.resources.OwnedResource(returnCapture.s3)
            build(returnCapture.s0 as String, io.prebindgen.covertest.resources.ResourcePair(requireNotNull(outputg0_g1_g0_g0_0), requireNotNull(outputg0_g1_g0_g1_0)), requireNotNull(outputg0_g2_0), io.prebindgen.covertest.values.DataFloats(returnCapture.s4 as ByteArray, returnCapture.s5, returnCapture.s6))
        } catch (failure: Throwable) {
            try { val owner = outputg0_g1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            try { val owner = outputg0_g2_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(returnCapture.s3) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun sampleEmit(withStack: Boolean, callback: io.prebindgen.covertest.SampleCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { withStack } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_g0_0: io.prebindgen.covertest.resources.OwnedResource? = null
        lateinit var callbackArgument0_0: io.prebindgen.covertest.resources.OwnedResource
        try {
            callbackOutput0_g0_g0_0 = io.prebindgen.covertest.resources.OwnedResource(raw0 as Long)
            callbackArgument0_0 = requireNotNull(callbackOutput0_g0_g0_0)
        } catch (failure: Throwable) {
            try { val owner = callbackOutput0_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_OwnedResource_e39aa0af54304c88(raw0 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_sample_emit_9330688a7aa8bf29(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun zBytesId(payload: io.prebindgen.covertest.resources.ZBytes, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { payload } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_z_bytes_id_624c3233c7fbae3a(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

public fun subscriberEmit(withStack: Boolean, callback: io.prebindgen.covertest.DeliverySampleCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { withStack } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        lateinit var callbackArgument0_0: io.prebindgen.covertest.resources.ZBytes
        try {
            callbackOutput0_g0_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw0 as Long)
            callbackArgument0_0 = requireNotNull(callbackOutput0_g0_g0_0)
        } catch (failure: Throwable) {
            try { val owner = callbackOutput0_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw0 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_subscriber_emit_3ed4854aa117f9c5(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun replyEmit(present: Boolean, withStack: Boolean, callback: io.prebindgen.covertest.ReplyCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { present } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { withStack } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackArgument0_0: io.prebindgen.covertest.resources.ZBytes? = null
        try {
            if (raw0 != 0L) {
            callbackOutput0_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw0 as Long)
            }
            callbackArgument0_0 = if (raw0 != 0L) requireNotNull(callbackOutput0_g0_0) else null
        } catch (failure: Throwable) {
            if (raw0 != 0L) {
            try { val owner = callbackOutput0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw0 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reply_emit_570955ab24163d8e(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun replyResultEmit(ok: Boolean, withAttachment: Boolean, withStack: Boolean, callback: io.prebindgen.covertest.ReplyResultCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { ok } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { withAttachment } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { withStack } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Boolean, raw1: Long, raw2: Long, raw3: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g1_g0_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackOutput0_g1_g0_g1_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackOutput0_g2_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackArgument0_0: Boolean = false
        var callbackArgument0_1: Boolean = false
        var callbackArgument0_2: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackArgument0_3: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackArgument0_4: io.prebindgen.covertest.resources.ZBytes? = null
        try {
            if (raw1 != 0L) {
            callbackOutput0_g1_g0_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw1 as Long)
            if (raw2 != 0L) {
            callbackOutput0_g1_g0_g1_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw2 as Long)
            }
            }
            if (raw3 != 0L) {
            callbackOutput0_g2_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw3 as Long)
            }
            callbackArgument0_0 = raw0 as Boolean
            callbackArgument0_1 = raw1 != 0L
            callbackArgument0_2 = if (raw1 != 0L) requireNotNull(callbackOutput0_g1_g0_g0_0) else null
            callbackArgument0_3 = if (raw1 != 0L) if (raw2 != 0L) requireNotNull(callbackOutput0_g1_g0_g1_g0_0) else null else null
            callbackArgument0_4 = if (raw3 != 0L) requireNotNull(callbackOutput0_g2_g0_0) else null
        } catch (failure: Throwable) {
            if (raw1 != 0L) {
            try { val owner = callbackOutput0_g1_g0_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw1 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            if (raw2 != 0L) {
            try { val owner = callbackOutput0_g1_g0_g1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw2 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            }
            }
            if (raw3 != 0L) {
            try { val owner = callbackOutput0_g2_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw3 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3, callbackArgument0_4)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reply_result_emit_b893d52c593f58cf(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun heldReplyNew(ok: Boolean, withAttachment: Boolean, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.resources.HeldReply> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.resources.HeldReply = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { ok } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { withAttachment } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_held_reply_new_73db7a8b87310ffe(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { returnCapture.bindingError(failure.message, false); 0L }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var output0: io.prebindgen.covertest.resources.HeldReply? = null
             try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldReply_001a8665e88aa2ec(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var output0: io.prebindgen.covertest.resources.HeldReply? = null
        try {
            output0 = io.prebindgen.covertest.resources.HeldReply(nativeResult)
            requireNotNull(output0)
        } catch (failure: Throwable) {
            try { val owner = output0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_HeldReply_001a8665e88aa2ec(nativeResult) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun apiRecordNew(onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_api_record_new_1c66bd6fa63a1f6a(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

public fun <R> apiRecordViews(onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (count: Long, label: String) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_String2_ErrorEmpty_1b009765d5d6eed0.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_api_record_views_18103c07542f54c4(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    build(returnCapture.s0, returnCapture.s1 as String)
    } finally { returnCapture.release() }
}

public fun ownedResourceId(`value`: io.prebindgen.covertest.resources.OwnedResource, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { `value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_owned_resource_id_226d1cb8f69ef53f(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    nativeResult
}

public fun ownedResourceDrops(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_owned_resource_drops_27038bacb19950fb(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun queryEmit(withPayload: Boolean, withAttachment: Boolean, encodingId: Int?, schema: ByteArray?, replies: io.prebindgen.covertest.resources.ReplyKeyExpr, callback: io.prebindgen.covertest.resources.QueryCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { withPayload } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { withAttachment } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (encodingId != null) run { val value = requireNotNull(encodingId); require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (schema != null) requireNotNull(requireNotNull(schema)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { replies.wireValue } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: String?, raw1: String?, raw2: Long, raw3: Int, raw4: ByteArray?, raw5: Long, raw6: Int, raw7: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g2_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackOutput0_g4_g0_0: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackOutput0_g6_0: io.prebindgen.covertest.resources.Query? = null
        lateinit var callbackArgument0_0: String
        lateinit var callbackArgument0_1: String
        var callbackArgument0_2: io.prebindgen.covertest.resources.ZBytes? = null
        var callbackArgument0_3: Boolean = false
        var callbackArgument0_4: Int? = null
        var callbackArgument0_5: ByteArray? = null
        var callbackArgument0_6: io.prebindgen.covertest.resources.ZBytes? = null
        lateinit var callbackArgument0_7: io.prebindgen.covertest.resources.ReplyKeyExpr
        lateinit var callbackArgument0_8: io.prebindgen.covertest.resources.Query
        try {
            if (raw2 != 0L) {
            callbackOutput0_g2_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw2 as Long)
            }
            if (raw3 != -1) {
            if (raw4 != null) {
            }
            }
            if (raw5 != 0L) {
            callbackOutput0_g4_g0_0 = io.prebindgen.covertest.resources.ZBytes(raw5 as Long)
            }
            callbackOutput0_g6_0 = io.prebindgen.covertest.resources.Query(raw7 as Long)
            callbackArgument0_0 = raw0 as String
            callbackArgument0_1 = raw1 as String
            callbackArgument0_2 = if (raw2 != 0L) requireNotNull(callbackOutput0_g2_g0_0) else null
            callbackArgument0_3 = raw3 != -1
            callbackArgument0_4 = if (raw3 != -1) raw3 as Int else null
            callbackArgument0_5 = if (raw3 != -1) if (raw4 != null) raw4 as ByteArray else null else null
            callbackArgument0_6 = if (raw5 != 0L) requireNotNull(callbackOutput0_g4_g0_0) else null
            callbackArgument0_7 = io.prebindgen.covertest.resources.ReplyKeyExpr.fromWire(raw6 as Int)
            callbackArgument0_8 = requireNotNull(callbackOutput0_g6_0)
        } catch (failure: Throwable) {
            if (raw2 != 0L) {
            try { val owner = callbackOutput0_g2_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw2 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            }
            if (raw5 != 0L) {
            try { val owner = callbackOutput0_g4_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw5 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            }
            try { val owner = callbackOutput0_g6_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Query_d3f0ccaaa550367d(raw7 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        callback.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3, callbackArgument0_4, callbackArgument0_5, callbackArgument0_6, callbackArgument0_7, callbackArgument0_8)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_emit_fea01daf99eb6e5e(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun queryKeyClones(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_key_clones_d20b6c45a4a62634(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun queryKeyDrops(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_key_drops_4c0da87323aecf57(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun queryEncodingClones(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_encoding_clones_6b8613225d5824de(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun queryEncodingDrops(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_encoding_drops_ee6aad1743aedb3b(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun queryDrops(onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val nativeResult = try { run { run { val nativeArgument0 = try { io.prebindgen.covertest.HandleValidationFailure } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_query_drops_e0dc541f9a28696b(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    (nativeResult).toULong()
}

public fun <A> apiRecordRowsFold(initial: A, onError: io.prebindgen.covertest.JniErrorHandler<A> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, fold: (A, count: Long, label: String) -> A): A = run {
    val __pb_sink = io.prebindgen.covertest.JNINative.SequenceCollector_api_record_rows_fold_3cd13ff4cf046193()
val __pb_rows = __pb_sink.rows
val __pb_outputAccepted = BooleanArray(1)
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { __pb_sink } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { __pb_outputAccepted } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_api_record_rows_fold_847767faa33a5dce(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var __pb_accumulator: A? = null
if (nativeResult == 0) {
var current = initial
for (__pb_rowIndex in 0 until __pb_rows.size) {
val __pb_fold_row = __pb_rows[__pb_rowIndex]


current = fold(current, __pb_fold_row.c0, __pb_fold_row.c1 as String)
}
__pb_accumulator = current
}

__pb_accumulator as A
    } finally { returnCapture.release() }
}

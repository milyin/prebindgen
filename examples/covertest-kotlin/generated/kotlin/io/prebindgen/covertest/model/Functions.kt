@file:Suppress("UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION")
package io.prebindgen.covertest.model

public fun <R> stampNew(secs: Long, nanos: Long, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Long, Long) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_stamp_new_e7d8c1d49f7ad8b1(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    build(returnCapture.s0, returnCapture.s1)
    } finally { returnCapture.release() }
}

public fun stampSeries(count: Long, onError: io.prebindgen.covertest.JniErrorHandler<kotlin.collections.List<io.prebindgen.covertest.model.Stamp>> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<io.prebindgen.covertest.model.Stamp> = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_stamp_series_6e20dc2f23531ae8(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.covertest.BulkReader? = null
var outputbulkRange: io.prebindgen.covertest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<io.prebindgen.covertest.model.Stamp>? = null
outputbulkReader = io.prebindgen.covertest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.r6fb7500ce7a7d884.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.r6d0b109c8e876cf0.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.covertest.BulkLayouts.r6d0b109c8e876cf0.size


outputbulkList!!.add(io.prebindgen.covertest.model.Stamp((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6d0b109c8e876cf0.offsets[0])) as Long, (requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6d0b109c8e876cf0.offsets[1])) as Long))
}

requireNotNull(outputbulkList)
    } finally { returnCapture.release() }
}

public fun annotatedNew(payloadId: Long, payloadSeq: Int, payloadValue: Double, payloadFlag: Boolean, ttl: Long?, priority: io.prebindgen.covertest.enums.Priority?, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Annotated> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Annotated = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { payloadId } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { payloadSeq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { payloadValue } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { payloadFlag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (ttl != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (ttl != null) requireNotNull(ttl) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (priority != null) run { val value = requireNotNull(priority).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_annotated_new_9a28e5487ffe5649(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s4 == 1) {
            }
            if (returnCapture.s9 == 1) {
            }
            if (returnCapture.s11 != -1) {
            }

io.prebindgen.covertest.model.Annotated(io.prebindgen.covertest.collections.Payload(returnCapture.s0, returnCapture.s1, returnCapture.s2, returnCapture.s3), if (returnCapture.s4 == 1) io.prebindgen.covertest.collections.Payload(returnCapture.s5, returnCapture.s6, returnCapture.s7, returnCapture.s8) else null, if (returnCapture.s9 == 1) returnCapture.s10 else null, if (returnCapture.s11 != -1) io.prebindgen.covertest.enums.Priority.fromWire(returnCapture.s11) else null)
    } finally { returnCapture.release() }
}

public fun annotatedAlternateValue(a: io.prebindgen.covertest.model.Annotated, onError: io.prebindgen.covertest.JniErrorHandler<Double?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Double? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Double2_ErrorEmpty_d769917070a97aae.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { a.payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { a.payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { a.payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { a.payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (a.alternate != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (a.alternate != null) requireNotNull(a.alternate).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (a.alternate != null) requireNotNull(a.alternate).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { if (a.alternate != null) requireNotNull(a.alternate).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (a.alternate != null) requireNotNull(a.alternate).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { (if (a.ttl != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (a.ttl != null) requireNotNull(a.ttl) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (a.priority != null) run { val value = requireNotNull(a.priority).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_annotated_alternate_value_9cf36b37e025c5ba(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

if (returnCapture.s0 == 1) returnCapture.s1 else null
    } finally { returnCapture.release() }
}

public fun annotatedTtl(a: io.prebindgen.covertest.model.Annotated, onError: io.prebindgen.covertest.JniErrorHandler<Long?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long2_ErrorEmpty_62eb913ef507b63c.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { a.payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { a.payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { a.payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { a.payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (a.alternate != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (a.alternate != null) requireNotNull(a.alternate).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (a.alternate != null) requireNotNull(a.alternate).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { if (a.alternate != null) requireNotNull(a.alternate).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (a.alternate != null) requireNotNull(a.alternate).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { (if (a.ttl != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (a.ttl != null) requireNotNull(a.ttl) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (a.priority != null) run { val value = requireNotNull(a.priority).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_annotated_ttl_c9f6bd191d7d9111(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

if (returnCapture.s0 == 1) returnCapture.s1 else null
    } finally { returnCapture.release() }
}

public fun annotatedPriority(a: io.prebindgen.covertest.model.Annotated, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.enums.Priority?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.enums.Priority? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { a.payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { a.payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { a.payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { a.payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (a.alternate != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (a.alternate != null) requireNotNull(a.alternate).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (a.alternate != null) requireNotNull(a.alternate).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { if (a.alternate != null) requireNotNull(a.alternate).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (a.alternate != null) requireNotNull(a.alternate).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { (if (a.ttl != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (a.ttl != null) requireNotNull(a.ttl) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (a.priority != null) run { val value = requireNotNull(a.priority).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_annotated_priority_086281d7c94cf8a2(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != -1) {
            }

if (nativeResult != -1) io.prebindgen.covertest.enums.Priority.fromWire(nativeResult) else null
    } finally { returnCapture.release() }
}

public fun annotatedPayloadValue(a: io.prebindgen.covertest.model.Annotated, onError: io.prebindgen.covertest.JniErrorHandler<Double> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Double = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { a.payload.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { a.payload.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { a.payload.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { a.payload.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (a.alternate != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (a.alternate != null) requireNotNull(a.alternate).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (a.alternate != null) requireNotNull(a.alternate).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { if (a.alternate != null) requireNotNull(a.alternate).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (a.alternate != null) requireNotNull(a.alternate).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { (if (a.ttl != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (a.ttl != null) requireNotNull(a.ttl) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (a.priority != null) run { val value = requireNotNull(a.priority).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_annotated_payload_value_53ebc4b00fdd19a0(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun observationNew(which: Int, withFallback: Boolean, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Observation> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Observation = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { which } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { withFallback } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_observation_new_b2a21401bf6aa2c7(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg1_g0_enumValue: io.prebindgen.covertest.model.Reading? = null
var outputg2_g0_enumValue: io.prebindgen.covertest.model.Reading? = null
outputg1_g0_enumValue = when (returnCapture.s1) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact(returnCapture.s2) }
2 -> {  io.prebindgen.covertest.model.Reading.Range(returnCapture.s3, returnCapture.s4) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled(returnCapture.s5 as String, io.prebindgen.covertest.enums.Priority.fromWire(returnCapture.s6)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion(returnCapture.s7) }
 else -> error("invalid native enum tag") }
            if (returnCapture.s8 != -2) {
outputg2_g0_enumValue = when (returnCapture.s8) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact(returnCapture.s9) }
2 -> {  io.prebindgen.covertest.model.Reading.Range(returnCapture.s10, returnCapture.s11) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled(returnCapture.s12 as String, io.prebindgen.covertest.enums.Priority.fromWire(returnCapture.s13)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion(returnCapture.s14) }
 else -> error("invalid native enum tag") }
            }

io.prebindgen.covertest.model.Observation(returnCapture.s0, requireNotNull(outputg1_g0_enumValue), if (returnCapture.s8 != -2) requireNotNull(outputg2_g0_enumValue) else null, returnCapture.s15 as String)
    } finally { returnCapture.release() }
}

public fun observationWhich(o: io.prebindgen.covertest.model.Observation, onError: io.prebindgen.covertest.JniErrorHandler<Int> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Int = run {
    val p0_w1_f1_tag = try { when (val value = requireNotNull(o.reading)) { is io.prebindgen.covertest.model.Reading.Missing -> 0
is io.prebindgen.covertest.model.Reading.Exact -> 1
is io.prebindgen.covertest.model.Reading.Range -> 2
is io.prebindgen.covertest.model.Reading.Labeled -> 3
is io.prebindgen.covertest.model.Reading.Companion -> 4 } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val p0_w1_f2_some_tag = try { if (o.fallback != null) (when (val value = requireNotNull(requireNotNull(o.fallback))) { is io.prebindgen.covertest.model.Reading.Missing -> 0
is io.prebindgen.covertest.model.Reading.Exact -> 1
is io.prebindgen.covertest.model.Reading.Range -> 2
is io.prebindgen.covertest.model.Reading.Labeled -> 3
is io.prebindgen.covertest.model.Reading.Companion -> 4 }) else (0) } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { o.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { p0_w1_f1_tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { (if (p0_w1_f1_tag == 1) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Exact).v0 else 0L) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { (if (p0_w1_f1_tag == 2) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Range).low else 0L) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (p0_w1_f1_tag == 2) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Range).high else 0L) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { (if (p0_w1_f1_tag == 3) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Labeled).v0 else null) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { if (p0_w1_f1_tag == 3) requireNotNull((if (p0_w1_f1_tag == 3) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Labeled).v1 else null)).wireValue else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { (if (p0_w1_f1_tag == 4) (requireNotNull(o.reading) as io.prebindgen.covertest.model.Reading.Companion).v0 else 0L) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument8 = try { if (o.fallback != null) run { val value = p0_w1_f2_some_tag; require(value != -2) { "invalid option payload" }; value } else -2 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument9 = try { if (o.fallback != null) (if (p0_w1_f2_some_tag == 1) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Exact).v0 else 0L) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument10 = try { if (o.fallback != null) (if (p0_w1_f2_some_tag == 2) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Range).low else 0L) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument11 = try { if (o.fallback != null) (if (p0_w1_f2_some_tag == 2) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Range).high else 0L) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument12 = try { if (o.fallback != null) (if (p0_w1_f2_some_tag == 3) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Labeled).v0 else null) else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument13 = try { if (o.fallback != null) if (p0_w1_f2_some_tag == 3) requireNotNull((if (p0_w1_f2_some_tag == 3) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Labeled).v1 else null)).wireValue else 0 else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument14 = try { if (o.fallback != null) (if (p0_w1_f2_some_tag == 4) (requireNotNull(requireNotNull(o.fallback)) as io.prebindgen.covertest.model.Reading.Companion).v0 else 0L) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument15 = try { o.note } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument16 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_observation_which_b08abf3b83734d9b(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7, nativeArgument8, nativeArgument9, nativeArgument10, nativeArgument11, nativeArgument12, nativeArgument13, nativeArgument14, nativeArgument15, nativeArgument16) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun readingOf(which: Int, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Reading> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Reading = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long_Long7_ErrorEmpty_549bc6554a760e95.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { which } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reading_of_90ad7c40f921a5ce(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputenumValue: io.prebindgen.covertest.model.Reading? = null
outputenumValue = when (returnCapture.s0) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact(returnCapture.s1) }
2 -> {  io.prebindgen.covertest.model.Reading.Range(returnCapture.s2, returnCapture.s3) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled(returnCapture.s4 as String, io.prebindgen.covertest.enums.Priority.fromWire(returnCapture.s5)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion(returnCapture.s6) }
 else -> error("invalid native enum tag") }

requireNotNull(outputenumValue)
    } finally { returnCapture.release() }
}

public fun readingMaybe(which: Int, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Reading?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Reading? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long_Long7_ErrorEmpty_549bc6554a760e95.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { which } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reading_maybe_f3affe39ff3389d5(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputenumValue: io.prebindgen.covertest.model.Reading? = null
            if (returnCapture.s0 != -2) {
outputenumValue = when (returnCapture.s0) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact(returnCapture.s1) }
2 -> {  io.prebindgen.covertest.model.Reading.Range(returnCapture.s2, returnCapture.s3) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled(returnCapture.s4 as String, io.prebindgen.covertest.enums.Priority.fromWire(returnCapture.s5)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion(returnCapture.s6) }
 else -> error("invalid native enum tag") }
            }

if (returnCapture.s0 != -2) requireNotNull(outputenumValue) else null
    } finally { returnCapture.release() }
}

public fun readingSeries(n: Int, onError: io.prebindgen.covertest.JniErrorHandler<kotlin.collections.List<io.prebindgen.covertest.model.Reading>> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<io.prebindgen.covertest.model.Reading> = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reading_series_5ae8c11cd807a4de(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.covertest.BulkReader? = null
var outputbulkRange: io.prebindgen.covertest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<io.prebindgen.covertest.model.Reading>? = null
outputbulkReader = io.prebindgen.covertest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.r1df728399bf6f9df.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.size
var outputbulkItem_enumValue: io.prebindgen.covertest.model.Reading? = null

outputbulkItem_enumValue = when ((requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[0])) as Int) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[1])) as Long) }
2 -> {  io.prebindgen.covertest.model.Reading.Range((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[2])) as Long, (requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[3])) as Long) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled((requireNotNull(outputbulkReader).text((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[4])) as String, io.prebindgen.covertest.enums.Priority.fromWire((requireNotNull(outputbulkReader).int((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[5])) as Int)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r6f99aff2ecd1d11b.offsets[6])) as Long) }
 else -> error("invalid native enum tag") }

outputbulkList!!.add(requireNotNull(outputbulkItem_enumValue))
}

requireNotNull(outputbulkList)
    } finally { returnCapture.release() }
}

public fun readingEach(n: Int, sink: io.prebindgen.covertest.model.ReadingCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Int, raw1: Long, raw2: Long, raw3: Long, raw4: String?, raw5: Int, raw6: Long) {
        var callbackCleanupFailure: Throwable? = null
var callbackOutput0_enumValue: io.prebindgen.covertest.model.Reading? = null
        lateinit var callbackArgument0_0: io.prebindgen.covertest.model.Reading
        try {
callbackOutput0_enumValue = when (raw0 as Int) { 0 -> {  io.prebindgen.covertest.model.Reading.Missing }
1 -> {  io.prebindgen.covertest.model.Reading.Exact(raw1 as Long) }
2 -> {  io.prebindgen.covertest.model.Reading.Range(raw2 as Long, raw3 as Long) }
3 -> {  io.prebindgen.covertest.model.Reading.Labeled(raw4 as String, io.prebindgen.covertest.enums.Priority.fromWire(raw5 as Int)) }
4 -> {  io.prebindgen.covertest.model.Reading.Companion(raw6 as Long) }
 else -> error("invalid native enum tag") }
            callbackArgument0_0 = requireNotNull(callbackOutput0_enumValue)
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        sink.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_reading_each_c813ebe26021451c(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun lookupOf(count: Long, total: Double, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Lookup> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Lookup = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long_String3_ErrorEmpty_88f96e73723eb19e.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_lookup_of_5bdb4e988f292269(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputa1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputenumValue: io.prebindgen.covertest.model.Lookup? = null
 if (returnCapture.s0 == 1) {             try { val owner = outputa1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
 }
        return@run onError.run(returnCapture.message) }

            var outputa1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputenumValue: io.prebindgen.covertest.model.Lookup? = null
        try {
outputenumValue = when (returnCapture.s0) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             outputa1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s1)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(outputa1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(returnCapture.s2 as String) }
 else -> error("invalid native enum tag") }
            requireNotNull(outputenumValue)
        } catch (failure: Throwable) {
if (returnCapture.s0 == 1) {             try { val owner = outputa1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s1) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun lookupEach(n: Long, total: Double, sink: io.prebindgen.covertest.model.LookupCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Int, raw1: Long, raw2: String?) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var callbackOutput0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        lateinit var callbackArgument0_0: io.prebindgen.covertest.model.Lookup
        var callbackFailure: Throwable? = null
        var callbackReady = false
        try {
            try {
callbackOutput0_enumValue = when (raw0 as Int) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             callbackOutput0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(raw1 as Long)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(callbackOutput0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(raw2 as String) }
 else -> error("invalid native enum tag") }
            callbackArgument0_0 = requireNotNull(callbackOutput0_enumValue)
        } catch (failure: Throwable) {
if (raw0 as Int == 1) {             try { val owner = callbackOutput0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw1 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
            callbackReady = true
            sink.run(callbackArgument0_0)
        } catch (failure: Throwable) {
            callbackFailure = failure
            throw failure
        } finally {
            if (callbackReady) {
if (raw0 as Int == 1) {             try { val owner = callbackOutput0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw1 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
                callbackCleanupFailure?.let { cleanup -> if (callbackFailure == null) throw cleanup else if (callbackFailure !== cleanup) callbackFailure.addSuppressed(cleanup) }
            }
        }

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_lookup_each_16fc8b2e55ae2989(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun verdictNew(id: Long, count: Long, total: Double, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Verdict> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Verdict = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Int_Long4_ErrorEmpty_5caa3ab8ab4e85ad.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_verdict_new_f8ae71618015d7d1(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg1_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg1_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
 if (returnCapture.s1 == 1) {             try { val owner = outputg1_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
 }
        return@run onError.run(returnCapture.message) }

            var outputg1_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg1_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        try {
outputg1_g0_enumValue = when (returnCapture.s1) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             outputg1_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s2)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(outputg1_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(returnCapture.s3 as String) }
 else -> error("invalid native enum tag") }
            io.prebindgen.covertest.model.Verdict(returnCapture.s0, requireNotNull(outputg1_g0_enumValue))
        } catch (failure: Throwable) {
if (returnCapture.s1 == 1) {             try { val owner = outputg1_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun dossierNew(note: Long, tag: Long, count: Long, total: Double, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.Dossier> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.Dossier = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long_Long3_ErrorEmpty_79a12ae7aeb06254.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { note } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_dossier_new_955af20245fbdfcd(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg1_g0_g1_0: io.prebindgen.covertest.analytics.SummaryValue? = null
             try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
        return@run onError.run(returnCapture.message) }

            var outputg1_g0_g1_0: io.prebindgen.covertest.analytics.SummaryValue? = null
        try {
            outputg1_g0_g1_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s2)
            io.prebindgen.covertest.Dossier(returnCapture.s0, io.prebindgen.covertest.Holder(returnCapture.s1, requireNotNull(outputg1_g0_g1_0)))
        } catch (failure: Throwable) {
            try { val owner = outputg1_g0_g1_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun reportEach(n: Long, sink: io.prebindgen.covertest.model.ReportCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Double, raw2: Int, raw3: Long, raw4: Long, raw5: Long, raw6: Long, raw7: Int, raw8: Long, raw9: String?, raw10: String?) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var callbackOutput0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var callbackArgument0_0: Long = 0L
        var callbackArgument0_1: Double = 0.0
        var callbackArgument0_2: Long? = null
        var callbackArgument0_3: Long? = null
        var callbackArgument0_4: Long = 0L
        var callbackArgument0_5: Long = 0L
        lateinit var callbackArgument0_6: io.prebindgen.covertest.model.Lookup
        lateinit var callbackArgument0_7: String
        try {
            if (raw2 == 1) {
            }
callbackOutput0_g0_g3_g0_enumValue = when (raw7 as Int) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             callbackOutput0_g0_g3_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(raw8 as Long)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(callbackOutput0_g0_g3_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(raw9 as String) }
 else -> error("invalid native enum tag") }
            callbackArgument0_0 = raw0 as Long
            callbackArgument0_1 = raw1 as Double
            callbackArgument0_2 = if (raw2 == 1) raw3 as Long else null
            callbackArgument0_3 = if (raw2 == 1) raw4 as Long else null
            callbackArgument0_4 = raw5 as Long
            callbackArgument0_5 = raw6 as Long
            callbackArgument0_6 = requireNotNull(callbackOutput0_g0_g3_g0_enumValue)
            callbackArgument0_7 = raw10 as String
        } catch (failure: Throwable) {
if (raw7 as Int == 1) {             try { val owner = callbackOutput0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw8 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        sink.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3, callbackArgument0_4, callbackArgument0_5, callbackArgument0_6, callbackArgument0_7)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_report_each_f2ccfcfe6a16e55d(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun <R> probeNew(seq: Long, count: Long, total: Double, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Long, io.prebindgen.covertest.model.Lookup?) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Int_Long4_ErrorEmpty_5caa3ab8ab4e85ad.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { count } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_probe_new_7f165e0cf77b62e7(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_g1_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg0_g1_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
             if (returnCapture.s1 != -2) {
if (returnCapture.s1 == 1) {             try { val owner = outputg0_g1_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_g1_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg0_g1_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        try {
            if (returnCapture.s1 != -2) {
outputg0_g1_g0_enumValue = when (returnCapture.s1) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             outputg0_g1_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s2)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(outputg0_g1_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(returnCapture.s3 as String) }
 else -> error("invalid native enum tag") }
            }
            build(returnCapture.s0, if (returnCapture.s1 != -2) requireNotNull(outputg0_g1_g0_enumValue) else null)
        } catch (failure: Throwable) {
            if (returnCapture.s1 != -2) {
if (returnCapture.s1 == 1) {             try { val owner = outputg0_g1_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s2) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun probeEach(n: Long, total: Double, sink: io.prebindgen.covertest.ProbeCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { total } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Int, raw2: Long, raw3: String?) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_g1_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var callbackOutput0_g0_g1_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var callbackArgument0_0: Long = 0L
        var callbackArgument0_1: io.prebindgen.covertest.model.Lookup? = null
        try {
            if (raw1 != -2) {
callbackOutput0_g0_g1_g0_enumValue = when (raw1 as Int) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             callbackOutput0_g0_g1_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(raw2 as Long)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(callbackOutput0_g0_g1_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(raw3 as String) }
 else -> error("invalid native enum tag") }
            }
            callbackArgument0_0 = raw0 as Long
            callbackArgument0_1 = if (raw1 != -2) requireNotNull(callbackOutput0_g0_g1_g0_enumValue) else null
        } catch (failure: Throwable) {
            if (raw1 != -2) {
if (raw1 as Int == 1) {             try { val owner = callbackOutput0_g0_g1_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw2 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
            }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        sink.run(callbackArgument0_0, callbackArgument0_1)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_probe_each_56eb6bdb1469c8de(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun <R> ledgerNew(n: Long, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Boolean, Long?, Double?, Long?, Long?, Long?, Long?, io.prebindgen.covertest.model.Lookup?, String?, Boolean, Long?, Double?, Long?, Long?, Long?, Long?, io.prebindgen.covertest.model.Lookup?, String?) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_ledger_new_810328d3ffcb4342(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) { if (returnCapture.discardSuccess) { val failure = IllegalArgumentException(returnCapture.message);         var outputg0_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg0_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var outputg1_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg1_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
             if (returnCapture.s2 != -1) {
if (returnCapture.s7 == 1) {             try { val owner = outputg0_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s8) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
            if (returnCapture.s13 != -1) {
if (returnCapture.s18 == 1) {             try { val owner = outputg1_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s19) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
 }
        return@run onError.run(returnCapture.message) }

            var outputg0_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg0_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var outputg1_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var outputg1_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        try {
            if (returnCapture.s2 != -1) {
            if (returnCapture.s2 == 1) {
            }
outputg0_g0_g0_g3_g0_enumValue = when (returnCapture.s7) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             outputg0_g0_g0_g3_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s8)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(outputg0_g0_g0_g3_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(returnCapture.s9 as String) }
 else -> error("invalid native enum tag") }
            }
            if (returnCapture.s13 != -1) {
            if (returnCapture.s13 == 1) {
            }
outputg1_g0_g0_g3_g0_enumValue = when (returnCapture.s18) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             outputg1_g0_g0_g3_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(returnCapture.s19)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(outputg1_g0_g0_g3_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(returnCapture.s20 as String) }
 else -> error("invalid native enum tag") }
            }
            build(returnCapture.s2 != -1, if (returnCapture.s2 != -1) returnCapture.s0 else null, if (returnCapture.s2 != -1) returnCapture.s1 else null, if (returnCapture.s2 != -1) if (returnCapture.s2 == 1) returnCapture.s3 else null else null, if (returnCapture.s2 != -1) if (returnCapture.s2 == 1) returnCapture.s4 else null else null, if (returnCapture.s2 != -1) returnCapture.s5 else null, if (returnCapture.s2 != -1) returnCapture.s6 else null, if (returnCapture.s2 != -1) requireNotNull(outputg0_g0_g0_g3_g0_enumValue) else null, if (returnCapture.s2 != -1) returnCapture.s10 as String else null, returnCapture.s13 != -1, if (returnCapture.s13 != -1) returnCapture.s11 else null, if (returnCapture.s13 != -1) returnCapture.s12 else null, if (returnCapture.s13 != -1) if (returnCapture.s13 == 1) returnCapture.s14 else null else null, if (returnCapture.s13 != -1) if (returnCapture.s13 == 1) returnCapture.s15 else null else null, if (returnCapture.s13 != -1) returnCapture.s16 else null, if (returnCapture.s13 != -1) returnCapture.s17 else null, if (returnCapture.s13 != -1) requireNotNull(outputg1_g0_g0_g3_g0_enumValue) else null, if (returnCapture.s13 != -1) returnCapture.s21 as String else null)
        } catch (failure: Throwable) {
            if (returnCapture.s2 != -1) {
if (returnCapture.s7 == 1) {             try { val owner = outputg0_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s8) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
            if (returnCapture.s13 != -1) {
if (returnCapture.s18 == 1) {             try { val owner = outputg1_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(returnCapture.s19) } catch (cleanup: Throwable) { if (failure !== cleanup) failure.addSuppressed(cleanup) }
 }
            }
            throw failure
        }
    } finally { returnCapture.release() }
}

public fun ledgerEach(n: Long, sink: io.prebindgen.covertest.LedgerCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { n } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long, raw1: Double, raw2: Int, raw3: Long, raw4: Long, raw5: Long, raw6: Long, raw7: Int, raw8: Long, raw9: String?, raw10: String?, raw11: Long, raw12: Double, raw13: Int, raw14: Long, raw15: Long, raw16: Long, raw17: Long, raw18: Int, raw19: Long, raw20: String?, raw21: String?) {
        var callbackCleanupFailure: Throwable? = null
        var callbackOutput0_g0_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var callbackOutput0_g0_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var callbackOutput0_g1_g0_g0_g3_g0_a1_g0_0: io.prebindgen.covertest.analytics.SummaryValue? = null
var callbackOutput0_g1_g0_g0_g3_g0_enumValue: io.prebindgen.covertest.model.Lookup? = null
        var callbackArgument0_0: Boolean = false
        var callbackArgument0_1: Long? = null
        var callbackArgument0_2: Double? = null
        var callbackArgument0_3: Long? = null
        var callbackArgument0_4: Long? = null
        var callbackArgument0_5: Long? = null
        var callbackArgument0_6: Long? = null
        var callbackArgument0_7: io.prebindgen.covertest.model.Lookup? = null
        var callbackArgument0_8: String? = null
        var callbackArgument0_9: Boolean = false
        var callbackArgument0_10: Long? = null
        var callbackArgument0_11: Double? = null
        var callbackArgument0_12: Long? = null
        var callbackArgument0_13: Long? = null
        var callbackArgument0_14: Long? = null
        var callbackArgument0_15: Long? = null
        var callbackArgument0_16: io.prebindgen.covertest.model.Lookup? = null
        var callbackArgument0_17: String? = null
        try {
            if (raw2 != -1) {
            if (raw2 == 1) {
            }
callbackOutput0_g0_g0_g0_g3_g0_enumValue = when (raw7 as Int) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             callbackOutput0_g0_g0_g0_g3_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(raw8 as Long)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(callbackOutput0_g0_g0_g0_g3_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(raw9 as String) }
 else -> error("invalid native enum tag") }
            }
            if (raw13 != -1) {
            if (raw13 == 1) {
            }
callbackOutput0_g1_g0_g0_g3_g0_enumValue = when (raw18 as Int) { 0 -> {  io.prebindgen.covertest.model.Lookup.Absent }
1 -> {             callbackOutput0_g1_g0_g0_g3_g0_a1_g0_0 = io.prebindgen.covertest.analytics.SummaryValue(raw19 as Long)
 io.prebindgen.covertest.model.Lookup.Found(requireNotNull(callbackOutput0_g1_g0_g0_g3_g0_a1_g0_0)) }
2 -> {  io.prebindgen.covertest.model.Lookup.Failed(raw20 as String) }
 else -> error("invalid native enum tag") }
            }
            callbackArgument0_0 = raw2 != -1
            callbackArgument0_1 = if (raw2 != -1) raw0 as Long else null
            callbackArgument0_2 = if (raw2 != -1) raw1 as Double else null
            callbackArgument0_3 = if (raw2 != -1) if (raw2 == 1) raw3 as Long else null else null
            callbackArgument0_4 = if (raw2 != -1) if (raw2 == 1) raw4 as Long else null else null
            callbackArgument0_5 = if (raw2 != -1) raw5 as Long else null
            callbackArgument0_6 = if (raw2 != -1) raw6 as Long else null
            callbackArgument0_7 = if (raw2 != -1) requireNotNull(callbackOutput0_g0_g0_g0_g3_g0_enumValue) else null
            callbackArgument0_8 = if (raw2 != -1) raw10 as String else null
            callbackArgument0_9 = raw13 != -1
            callbackArgument0_10 = if (raw13 != -1) raw11 as Long else null
            callbackArgument0_11 = if (raw13 != -1) raw12 as Double else null
            callbackArgument0_12 = if (raw13 != -1) if (raw13 == 1) raw14 as Long else null else null
            callbackArgument0_13 = if (raw13 != -1) if (raw13 == 1) raw15 as Long else null else null
            callbackArgument0_14 = if (raw13 != -1) raw16 as Long else null
            callbackArgument0_15 = if (raw13 != -1) raw17 as Long else null
            callbackArgument0_16 = if (raw13 != -1) requireNotNull(callbackOutput0_g1_g0_g0_g3_g0_enumValue) else null
            callbackArgument0_17 = if (raw13 != -1) raw21 as String else null
        } catch (failure: Throwable) {
            if (raw2 != -1) {
if (raw7 as Int == 1) {             try { val owner = callbackOutput0_g0_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw8 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
            }
            if (raw13 != -1) {
if (raw18 as Int == 1) {             try { val owner = callbackOutput0_g1_g0_g0_g3_g0_a1_g0_0; if (owner != null) owner.close() else io.prebindgen.covertest.JNINative.drop_Summary_caa4a50522c6b815(raw19 as Long) } catch (cleanup: Throwable) { if (callbackCleanupFailure == null) callbackCleanupFailure = cleanup else if (callbackCleanupFailure !== cleanup) callbackCleanupFailure!!.addSuppressed(cleanup) }
 }
            }
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        sink.run(callbackArgument0_0, callbackArgument0_1, callbackArgument0_2, callbackArgument0_3, callbackArgument0_4, callbackArgument0_5, callbackArgument0_6, callbackArgument0_7, callbackArgument0_8, callbackArgument0_9, callbackArgument0_10, callbackArgument0_11, callbackArgument0_12, callbackArgument0_13, callbackArgument0_14, callbackArgument0_15, callbackArgument0_16, callbackArgument0_17)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_ledger_each_3fd9f7522f287bfb(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun <R> spanHolderNew(seq: Long, requiredMs: ULong, delayMs: Long, onError: io.prebindgen.covertest.JniErrorHandler<R> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Boolean, ULong?, ULong?) -> R): R = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { requiredMs.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { delayMs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_span_holder_new_5cc90ca1a4c082ad(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 != 86400001L) {
            if (returnCapture.s1 != 86400001L) {
            }
            }

build(returnCapture.s0 != 86400001L, if (returnCapture.s0 != 86400001L) (returnCapture.s0).toULong() else null, if (returnCapture.s0 != 86400001L) if (returnCapture.s1 != 86400001L) (returnCapture.s1).toULong() else null else null)
    } finally { returnCapture.release() }
}

public fun boxedNoteEcho(note: String?, onError: io.prebindgen.covertest.JniErrorHandler<String?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): String? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { if (note != null) requireNotNull(requireNotNull(note)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_note_echo_2bd8cbcc1f0a3487(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != null) {
            }

if (nativeResult != null) nativeResult as String else null
    } finally { returnCapture.release() }
}

public fun plainNoteEcho(note: String?, onError: io.prebindgen.covertest.JniErrorHandler<String?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): String? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { if (note != null) requireNotNull(requireNotNull(note)) { "invalid option payload" } else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_plain_note_echo_04effec8337b6f4f(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != null) {
            }

if (nativeResult != null) nativeResult as String else null
    } finally { returnCapture.release() }
}

public fun wrappedFieldsSum(w: io.prebindgen.covertest.WrappedFields, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { w.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { (if (w.boxed != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (w.boxed != null) requireNotNull(w.boxed) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { (if (w.plain != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (w.plain != null) requireNotNull(w.plain) else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { w.boxed_enum.wireValue } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { w.plain_enum.wireValue } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument7 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_wrapped_fields_sum_030620cb9267aa06(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6, nativeArgument7) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun boxedPayloadId(p: io.prebindgen.covertest.collections.Payload, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { p.seq } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { p.`value` } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { p.flag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_payload_id_cdcd7e48aaef262c(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun boxedOptPayloadId(p: io.prebindgen.covertest.collections.Payload?, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { (if (p != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (p != null) requireNotNull(p).id else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (p != null) requireNotNull(p).seq else 0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (p != null) requireNotNull(p).`value` else 0.0 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { if (p != null) requireNotNull(p).flag else false } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_opt_payload_id_0dbe2b5298f61a4f(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun boxedOptPriorityWeight(p: io.prebindgen.covertest.enums.Priority?, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { if (p != null) run { val value = requireNotNull(p).wireValue; require(value != -1) { "invalid option payload" }; value } else -1 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_opt_priority_weight_c23a4320e49ae738(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun boxedElemIdSum(ps: kotlin.collections.List<io.prebindgen.covertest.collections.Payload>, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val p0_w1_elements = try { if (true) ps?.toList()?.let { p0_w1_snapshot -> kotlin.Array<kotlin.Any?>(p0_w1_snapshot.size) { p0_w1_index -> val p0_w6 = p0_w1_snapshot[p0_w1_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6.id }, io.prebindgen.covertest.InputValidation.value { p0_w6.seq }, io.prebindgen.covertest.InputValidation.value { p0_w6.`value` }, io.prebindgen.covertest.InputValidation.value { p0_w6.flag }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p0_w1_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_elem_id_sum_ddf3f1a9580fbf27(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun boxedRunIdSum(ps: kotlin.collections.List<io.prebindgen.covertest.collections.Payload>, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val p0_w2_elements = try { if (true) ps?.toList()?.let { p0_w2_snapshot -> kotlin.Array<kotlin.Any?>(p0_w2_snapshot.size) { p0_w2_index -> val p0_w6 = p0_w2_snapshot[p0_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6.id }, io.prebindgen.covertest.InputValidation.value { p0_w6.seq }, io.prebindgen.covertest.InputValidation.value { p0_w6.`value` }, io.prebindgen.covertest.InputValidation.value { p0_w6.flag }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p0_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_run_id_sum_092ec12d9fb96664(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun holderTagOr(h: io.prebindgen.covertest.Holder?, fallback: Long, onError: io.prebindgen.covertest.JniErrorHandler<Long> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Long = run {
    val __pb_p0_w3_field0 = try { if (h != null) (requireNotNull(h).tag) else (0L) } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val __pb_p0_w3_field1 = try { if (h != null) (requireNotNull(h).summary) else (null) } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { if (h != null) (if (true) __pb_p0_w3_field1 else null) else null } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withGcHandleLocks(__pb_handle0) { val ownership = LongArray(1) { -1L }
        try { run { val nativeArgument0 = try { (if (h != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (h != null) __pb_p0_w3_field0 else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { fallback } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { ownership } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_holder_tag_or_f80857272da5508d(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5) } } finally { if (ownership[0] >= 0L) { val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { it.markConsumed() }; __pb_handle0?.let { __pb_consume(it) } } else { var remaining = -1L - ownership[0]; val __pb_consume: (io.prebindgen.covertest.NativeHandle) -> Unit = { handle -> if (remaining > 0L) { handle.markConsumed(); remaining-- } }; __pb_handle0?.let { __pb_consume(it) } } } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    nativeResult
    } finally { returnCapture.release() }
}

public fun <R> boxedLatest(a: io.prebindgen.covertest.analytics.SummaryVault, onError: io.prebindgen.covertest.JniErrorHandler<R?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }, build: (Long, Double) -> R): R? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long_Double3_ErrorEmpty_ba200782d080575f.acquire()
    try {
val nativeResult = try { run { val __pb_handle0: io.prebindgen.covertest.NativeHandle? = try { a } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid handle") }; io.prebindgen.covertest.withHandleLocks(__pb_handle0) { run { val nativeArgument0 = try { __pb_handle0?.raw ?: 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_latest_9807f9c8f21095d0(nativeArgument0, nativeArgument1) } } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

        if (!(returnCapture.s0 == 1)) return@run null

build(returnCapture.s1, returnCapture.s2)
    } finally { returnCapture.release() }
}

public fun holdEcho(h: io.prebindgen.covertest.model.Hold, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Hold> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Hold = run {
    val p0_w1_tag = try { when (val value = requireNotNull(h)) { is io.prebindgen.covertest.model.Hold.Indefinite -> 0
is io.prebindgen.covertest.model.Hold.For -> 1 } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Int_Long2_ErrorEmpty_62eb913ef507b63c.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p0_w1_tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { (if (p0_w1_tag == 1) (requireNotNull(h) as io.prebindgen.covertest.model.Hold.For).v0 else 0uL).toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_hold_echo_07978a47dfc23797(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputenumValue: io.prebindgen.covertest.model.Hold? = null
outputenumValue = when (returnCapture.s0) { 0 -> {  io.prebindgen.covertest.model.Hold.Indefinite }
1 -> {  io.prebindgen.covertest.model.Hold.For((returnCapture.s1).toULong()) }
 else -> error("invalid native enum tag") }

requireNotNull(outputenumValue)
    } finally { returnCapture.release() }
}

public fun holdPolicyEcho(p: io.prebindgen.covertest.model.HoldPolicy, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.HoldPolicy> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.HoldPolicy = run {
    val p0_w1_f0_tag = try { when (val value = requireNotNull(p.hold)) { is io.prebindgen.covertest.model.Hold.Indefinite -> 0
is io.prebindgen.covertest.model.Hold.For -> 1 } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val p0_w1_f1_some_tag = try { if (p.grace != null) (when (val value = requireNotNull(requireNotNull(p.grace))) { is io.prebindgen.covertest.model.Hold.Indefinite -> 0
is io.prebindgen.covertest.model.Hold.For -> 1 }) else (0) } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Int_Long_Int4_ErrorEmpty_36006a8dacac5e29.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p0_w1_f0_tag } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { (if (p0_w1_f0_tag == 1) (requireNotNull(p.hold) as io.prebindgen.covertest.model.Hold.For).v0 else 0uL).toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { if (p.grace != null) run { val value = p0_w1_f1_some_tag; require(value != -2) { "invalid option payload" }; value } else -2 } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { if (p.grace != null) (if (p0_w1_f1_some_tag == 1) (requireNotNull(requireNotNull(p.grace)) as io.prebindgen.covertest.model.Hold.For).v0 else 0uL).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_hold_policy_echo_085c82d4fb2701f0(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg0_g0_enumValue: io.prebindgen.covertest.model.Hold? = null
var outputg1_g0_enumValue: io.prebindgen.covertest.model.Hold? = null
outputg0_g0_enumValue = when (returnCapture.s0) { 0 -> {  io.prebindgen.covertest.model.Hold.Indefinite }
1 -> {  io.prebindgen.covertest.model.Hold.For((returnCapture.s1).toULong()) }
 else -> error("invalid native enum tag") }
            if (returnCapture.s2 != -2) {
outputg1_g0_enumValue = when (returnCapture.s2) { 0 -> {  io.prebindgen.covertest.model.Hold.Indefinite }
1 -> {  io.prebindgen.covertest.model.Hold.For((returnCapture.s3).toULong()) }
 else -> error("invalid native enum tag") }
            }

io.prebindgen.covertest.model.HoldPolicy(requireNotNull(outputg0_g0_enumValue), if (returnCapture.s2 != -2) requireNotNull(outputg1_g0_enumValue) else null)
    } finally { returnCapture.release() }
}

public fun unsignedRoundTrip(byte: Int, short: Int, int: Long, long: ULong, maybeLong: ULong?, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.Unsigned> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.Unsigned = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Int_Long6_ErrorEmpty_b3ecce38dd00826e.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { byte } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { short } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { int } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { long.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (maybeLong != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (maybeLong != null) requireNotNull(maybeLong).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_unsigned_round_trip_b59be7bd92f5b575(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s4 == 1) {
            }

io.prebindgen.covertest.model.Unsigned(returnCapture.s0, returnCapture.s1, returnCapture.s2, (returnCapture.s3).toULong(), if (returnCapture.s4 == 1) (returnCapture.s5).toULong() else null)
    } finally { returnCapture.release() }
}

public fun unsignedOptional(`value`: ULong?, onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long2_ErrorEmpty_62eb913ef507b63c.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { (if (`value` != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (`value` != null) requireNotNull(`value`).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_unsigned_optional_7f17c540c43bf08f(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

if (returnCapture.s0 == 1) (returnCapture.s1).toULong() else null
    } finally { returnCapture.release() }
}

public fun unsignedDataMaybe(`value`: io.prebindgen.covertest.model.Unsigned, onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val returnCapture = io.prebindgen.covertest.Return_Int_Long2_ErrorEmpty_62eb913ef507b63c.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.byte } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.short } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.int } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { `value`.long.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { (if (`value`.maybe_long != null) 1 else 0) } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument5 = try { if (`value`.maybe_long != null) requireNotNull(`value`.maybe_long).toLong() else 0L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument6 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_unsigned_data_maybe_c5dcc7ac1250be0b(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4, nativeArgument5, nativeArgument6) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s0 == 1) {
            }

if (returnCapture.s0 == 1) (returnCapture.s1).toULong() else null
    } finally { returnCapture.release() }
}

public fun unsignedEmit(`value`: ULong, f: io.prebindgen.covertest.u64Callback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackArgument0_0: ULong = 0UL
        try {
            callbackArgument0_0 = (raw0 as Long).toULong()
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_unsigned_emit_294a3efbcd28e025(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun unsignedSeries(onError: io.prebindgen.covertest.JniErrorHandler<kotlin.collections.List<ULong>> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): kotlin.collections.List<ULong> = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_unsigned_series_26d36c8fbd561d3b(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputbulkReader: io.prebindgen.covertest.BulkReader? = null
var outputbulkRange: io.prebindgen.covertest.BulkRange? = null
var outputbulkList: kotlin.collections.MutableList<ULong>? = null
outputbulkReader = io.prebindgen.covertest.BulkReader(nativeResult as ByteArray)
outputbulkRange = requireNotNull(outputbulkReader).rows(((requireNotNull(outputbulkReader).range((0) + io.prebindgen.covertest.BulkLayouts.rec539bce934452f1.offsets[0])) as io.prebindgen.covertest.BulkRange?), io.prebindgen.covertest.BulkLayouts.r7f53c1c567303d43.size)
outputbulkList = kotlin.collections.ArrayList(outputbulkRange!!.length)
for (outputbulkIndex in 0 until outputbulkRange!!.length) {
val outputbulkBase = outputbulkRange!!.offset + outputbulkIndex * io.prebindgen.covertest.BulkLayouts.r7f53c1c567303d43.size


outputbulkList!!.add(((requireNotNull(outputbulkReader).long((outputbulkBase) + io.prebindgen.covertest.BulkLayouts.r7f53c1c567303d43.offsets[0])) as Long).toULong())
}

requireNotNull(outputbulkList)
    } finally { returnCapture.release() }
}

public fun blobValueNew(secs: Long, id: ByteArray, chunks: kotlin.collections.List<ByteArray>, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.BlobValue> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.BlobValue = run {
    val p2_w1_elements = try { if (true) chunks?.toList()?.let { p2_w1_snapshot -> kotlin.Array<kotlin.Any?>(p2_w1_snapshot.size) { p2_w1_index -> val p2_w5 = p2_w1_snapshot[p2_w1_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p2_w5 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Long_Long_ByteArray4_ErrorEmpty_5366186af5f50096.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { p2_w1_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_blob_value_with_chunks_750d617ee6269075(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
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

public fun chunkListEcho(`value`: io.prebindgen.covertest.model.ChunkList, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.ChunkList> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.ChunkList = run {
    val p0_w2_elements = try { if (true) `value`.chunks?.toList()?.let { p0_w2_snapshot -> kotlin.Array<kotlin.Any?>(p0_w2_snapshot.size) { p0_w2_index -> val p0_w6 = p0_w2_snapshot[p0_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { p0_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_chunk_list_echo_5e33acc4984ddacd(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    var outputg0_g0_list: kotlin.collections.MutableList<ByteArray>? = null
outputg0_g0_list = kotlin.collections.ArrayList((nativeResult as kotlin.Array<*>).size)
for (outputg0_g0_index in (nativeResult as kotlin.Array<*>).indices) {
val outputg0_g0__row = (nativeResult as kotlin.Array<*>)[outputg0_g0_index] as io.prebindgen.covertest.JNINative.SequenceRow_ByteArray_1_92dc0f7ab995287c


outputg0_g0_list.add(outputg0_g0__row.c0 as ByteArray)
}

io.prebindgen.covertest.model.ChunkList(requireNotNull(outputg0_g0_list))
    } finally { returnCapture.release() }
}

public fun blobValueEcho(`value`: io.prebindgen.covertest.model.BlobValue, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.BlobValue> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.BlobValue = run {
    val p0_w2_elements = try { if (true) `value`.chunks?.toList()?.let { p0_w2_snapshot -> kotlin.Array<kotlin.Any?>(p0_w2_snapshot.size) { p0_w2_index -> val p0_w6 = p0_w2_snapshot[p0_w2_index]
kotlin.arrayOf<kotlin.Any?>(io.prebindgen.covertest.InputValidation.value { p0_w6 }) } } else null } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
val returnCapture = io.prebindgen.covertest.Return_Long_Long_ByteArray4_ErrorEmpty_5366186af5f50096.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.stamp.secs } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { `value`.stamp.nanos } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { `value`.id } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument3 = try { p0_w2_elements } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument4 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_blob_value_echo_711e78e87dab6447(nativeArgument0, nativeArgument1, nativeArgument2, nativeArgument3, nativeArgument4) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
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

public fun durationOptional(value_c2da6115cd444ccd: ULong?, onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { if (value_c2da6115cd444ccd != null) run { val value = requireNotNull(value_c2da6115cd444ccd).toLong(); require(value != 86400001L) { "invalid option payload" }; value } else 86400001L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_duration_optional_50d68bb7891d1c4d(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != 86400001L) {
            }

if (nativeResult != 86400001L) (nativeResult).toULong() else null
    } finally { returnCapture.release() }
}

public fun boxedDurationEcho(`value`: ULong, onError: io.prebindgen.covertest.JniErrorHandler<ULong> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_boxed_duration_echo_7224155f50e2988b(nativeArgument0, nativeArgument1) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    (nativeResult).toULong()
    } finally { returnCapture.release() }
}

public fun durationBoundaryEcho(value_c2da6115cd444ccd: io.prebindgen.covertest.model.DurationBoundary, onError: io.prebindgen.covertest.JniErrorHandler<io.prebindgen.covertest.model.DurationBoundary> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): io.prebindgen.covertest.model.DurationBoundary = run {
    val returnCapture = io.prebindgen.covertest.Return_Long_Long2_ErrorEmpty_951bc171243c8a73.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { value_c2da6115cd444ccd.required.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { if (value_c2da6115cd444ccd.delay != null) run { val value = requireNotNull(value_c2da6115cd444ccd.delay).toLong(); require(value != 86400001L) { "invalid option payload" }; value } else 86400001L } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_duration_boundary_echo_1f8fcd49aa634be5(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (returnCapture.s1 != 86400001L) {
            }

io.prebindgen.covertest.model.DurationBoundary((returnCapture.s0).toULong(), if (returnCapture.s1 != 86400001L) (returnCapture.s1).toULong() else null)
    } finally { returnCapture.release() }
}

public fun durationEmit(`value`: ULong, f: io.prebindgen.covertest.DurationCallback, onError: io.prebindgen.covertest.JniErrorHandler<Unit> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): Unit = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { `value`.toLong() } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument1 = try { object {
    @Suppress("UNUSED_PARAMETER", "UNUSED_VARIABLE", "UNCHECKED_CAST", "UNNECESSARY_NOT_NULL_ASSERTION", "USELESS_CAST", "VARIABLE_WITH_REDUNDANT_INITIALIZER")
    fun run(raw0: Long) {
        var callbackCleanupFailure: Throwable? = null
        var callbackArgument0_0: ULong = 0UL
        try {
            callbackArgument0_0 = (raw0 as Long).toULong()
        } catch (failure: Throwable) {
            callbackCleanupFailure?.let { if (failure !== it) failure.addSuppressed(it) }
            throw failure
        }
        f.run(callbackArgument0_0)

    }
} } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; val nativeArgument2 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_duration_emit_024b9a6b1b27b65b(nativeArgument0, nativeArgument1, nativeArgument2) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

    return@run
    } finally { returnCapture.release() }
}

public fun durationOutOfRange(onError: io.prebindgen.covertest.JniErrorHandler<ULong?> = io.prebindgen.covertest.JniErrorHandler { message -> throw IllegalArgumentException(message) }): ULong? = run {
    val returnCapture = io.prebindgen.covertest.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
    try {
val nativeResult = try { run { run { val nativeArgument0 = try { returnCapture } catch (failure: IllegalArgumentException) { throw io.prebindgen.covertest.HandleValidationFailure(failure.message ?: "invalid input") }; io.prebindgen.covertest.JNINative.call_duration_out_of_range_93e8327625245d1e(nativeArgument0) } } } catch (failure: io.prebindgen.covertest.HandleValidationFailure) { return@run onError.run(failure.message) }
    if (returnCapture.status == 2) {
        return@run onError.run(returnCapture.message) }

                if (nativeResult != 86400001L) {
            }

if (nativeResult != 86400001L) (nativeResult).toULong() else null
    } finally { returnCapture.release() }
}

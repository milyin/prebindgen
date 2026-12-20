package io.prebindgen.covertest

import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.enums.Priority
import io.prebindgen.covertest.model.Annotated
import io.prebindgen.covertest.model.BlobValue
import io.prebindgen.covertest.model.ChunkGroups
import io.prebindgen.covertest.model.ChunkList
import io.prebindgen.covertest.model.ChunkScores
import io.prebindgen.covertest.model.Stamp
import io.prebindgen.covertest.model.Unsigned
import io.prebindgen.covertest.model.annotatedAlternateValue
import io.prebindgen.covertest.model.annotatedNew
import io.prebindgen.covertest.model.annotatedPayloadValue
import io.prebindgen.covertest.model.annotatedPriority
import io.prebindgen.covertest.model.annotatedTtl
import io.prebindgen.covertest.model.blobValueEcho
import io.prebindgen.covertest.model.blobValueNew
import io.prebindgen.covertest.model.chunkListEcho
import io.prebindgen.covertest.model.stampNew
import io.prebindgen.covertest.model.stampSeries
import io.prebindgen.covertest.model.unsignedDataMaybe
import io.prebindgen.covertest.model.unsignedEmit
import io.prebindgen.covertest.model.unsignedRoundTrip
import io.prebindgen.covertest.model.unsignedSeries
import io.prebindgen.covertest.values.*
import java.math.BigInteger

private fun invalidData(action: () -> Unit) {
    try { action() } catch (_: IllegalArgumentException) { return }
    error("expected data conversion failure")
}

private fun checkStamps() {
    val stamp = stampNew(7, 42, build = ::Stamp)
    val same = stampNew(7, 42, build = ::Stamp)
    check(stamp.secs == 7L && stamp.nanos == 42L)
    check(stamp == same && stamp.hashCode() == same.hashCode())
    check(hashSetOf(stamp, same).size == 1)
    check(stamp != Stamp(8, 42) && stamp != Stamp(7, 43))
    check(stamp.toString() == "Stamp(secs=7, nanos=42)")

    val series: List<Stamp> = stampSeries(3)
    check(series == listOf(Stamp(0, 0), Stamp(1, 0), Stamp(2, 0)))
    check(stampSeries(0).isEmpty())
    check(stampSeries(-1).isEmpty())
    check(stampSeries(3) == series)
    println("Kotlin Stamp values and ordered series PASS")
}

private fun checkAnnotated() {
    val primary = Payload(4_294_967_303L, -7, 2.5, true)
    val alternates = listOf(null, Payload(0, 0, 0.0, false), Payload(3, 5, 11.0, true))

    fun checkReads(record: Annotated) {
        val original = record.copy(payload = record.payload.copy(), alternate = record.alternate?.copy())
        repeat(2) {
            check(annotatedPayloadValue(record) == original.payload.value) { "Primary in $original" }
            check(annotatedAlternateValue(record) == original.alternate?.value) { "Alternate in $original" }
            check(annotatedTtl(record) == original.ttl) { "TTL in $original" }
            check(annotatedPriority(record) == original.priority) { "Priority in $original" }
            check(record == original) { "Changed $original to $record" }
        }
    }

    for (ttl in listOf(null, 0L, 30L, Long.MAX_VALUE)) {
        for (priority in listOf(null, Priority.Low, Priority.High)) {
            val result = annotatedNew(primary.id, primary.seq, primary.value, primary.flag, ttl, priority)
            check(result == Annotated(primary, null, ttl, priority)) { "Unexpected constructor result: $result" }
            checkReads(result)
            for (alternate in alternates) {
                checkReads(Annotated(primary, alternate, ttl, priority))
            }
        }
    }
    println("Kotlin Annotated constructor and independent optional fields PASS")
}

private fun checkByteLists() {
    val chunks = listOf(byteArrayOf(9), byteArrayOf(), byteArrayOf(8, -7))
    val blob = blobValueNew(7, byteArrayOf(1, 2), chunks)
    val echoed = blobValueEcho(blob)
    check(echoed.chunks.size == chunks.size)
    for (i in chunks.indices) {
        check(echoed.chunks[i] !== blob.chunks[i])
        check(echoed.chunks[i].contentEquals(chunks[i]))
    }
    check(blob == echoed) { "Equal bytes after JNI round trip but unequal values: $blob vs $echoed" }
    check(blob.hashCode() == echoed.hashCode())
    check(echoed in hashSetOf(blob))
    check(blob.toString().contains("chunks=[[9], [], [8, -7]]"))
    check(blob.copy(chunks = chunks.reversed()) != blob)
    check(blob.copy().chunks === blob.chunks)

    val value = ChunkList(chunks)
    val copy = value.copy(chunks = chunks.map { it.copyOf() })
    val returned = chunkListEcho(value)
    check(value == copy && copy == returned)
    check(value.hashCode() == copy.hashCode() && copy.hashCode() == returned.hashCode())
    check(value.hashCode() == chunks.map { it.toList() }.hashCode())
    check(hashSetOf(value, copy, returned).size == 1)
    check(returned in hashSetOf(value))
    check(value.toString() == "ChunkList(chunks=[[9], [], [8, -7]])")
    check(value != value.copy(chunks = chunks.dropLast(1) + byteArrayOf(8, -6)))
    check(value != value.copy(chunks = chunks.dropLast(1) + byteArrayOf(8)))
    check(value != value.copy(chunks = chunks.dropLast(1)))
    check(value != value.copy(chunks = chunks.reversed()))
    val empty = ChunkList(emptyList())
    check(chunkListEcho(empty) == empty && empty.toString() == "ChunkList(chunks=[])")
    val groups = ChunkGroups(listOf(null, listOf(null, byteArrayOf(1))))
    val same = ChunkGroups(listOf(null, listOf(null, byteArrayOf(1))))
    check(groups == same && groups.hashCode() == same.hashCode())
    check(groups.toString() == "ChunkGroups(groups=[null, [null, [1]]])")
    check(groups != ChunkGroups(listOf(emptyList(), listOf(null, byteArrayOf(1)))))
    check(ChunkGroups(null) != ChunkGroups(emptyList()))
    check(ChunkGroups(null) == ChunkGroups(null) && ChunkGroups(null).hashCode() == 0)
    println("Kotlin byte-list value semantics PASS: $returned")
}

private fun checkChunkScores() {
    val missing = ChunkScores(listOf(byteArrayOf(9)), null, null, kotlin = 7)
    fun checkEqual(value: ChunkScores) {
        val copy = value.copy(chunks = value.chunks.map { it.copyOf() })
        check(value == copy && value.hashCode() == copy.hashCode())
        check(copy in hashSetOf(value))
    }
    checkEqual(missing)
    check(missing != missing.copy(kotlin = 8))
    for (nan in listOf(missing.copy(f = Float.NaN), missing.copy(d = Double.NaN))) {
        checkEqual(nan)
        check(nan != missing && missing != nan)
    }
    val zero = missing.copy(f = 0.0f, d = 0.0)
    checkEqual(zero)
    for (negative in listOf(zero.copy(f = -0.0f), zero.copy(d = -0.0))) {
        checkEqual(negative)
        check(zero != negative && negative !in hashSetOf(zero))
    }
    println("Kotlin nullable float and double byte-list equality PASS")
}

private fun checkUnsigned() {
    val max = unsignedRoundTrip(255, 65_535, 4_294_967_295L, ULong.MAX_VALUE, ULong.MAX_VALUE)
    check(max == Unsigned(255, 65_535, 4_294_967_295L, ULong.MAX_VALUE, ULong.MAX_VALUE))
    val absent = max.copy(maybe_long = null)
    val zero = max.copy(maybe_long = 0uL)
    val topBit = max.copy(maybe_long = 1uL shl 63)
    repeat(32) {
        check(unsignedDataMaybe(absent) == null)
        check(unsignedDataMaybe(zero) == 0uL)
        check(unsignedDataMaybe(topBit) == (1uL shl 63))
        check(unsignedDataMaybe(max) == ULong.MAX_VALUE)
    }

    for (invalid in listOf(
        max.copy(byte = -1), max.copy(byte = 256),
        max.copy(short = -1), max.copy(short = 65_536),
        max.copy(int = -1L), max.copy(int = 4_294_967_296L),
    )) {
        val errors = mutableListOf<String?>()
        val fallback = unsignedDataMaybe(invalid) { message ->
            errors.add(message)
            7uL
        }
        check(fallback == 7uL && errors.singleOrNull()?.contains("out of range") == true) {
            "Unexpected result for $invalid: $fallback, $errors"
        }
        check(unsignedDataMaybe(max) == ULong.MAX_VALUE)
    }

    val emitted = mutableListOf<ULong>()
    unsignedEmit(ULong.MAX_VALUE, u64Callback { emitted.add(it) })
    check(emitted == listOf(ULong.MAX_VALUE))
    check(unsignedSeries() == listOf(0uL, ULong.MAX_VALUE))
    println("Kotlin borrowed unsigned fields, range recovery, callback and list PASS")
}

fun checkDataClasses() {
    checkStamps()
    checkAnnotated()
    checkUnsigned()
    checkByteLists()
    checkChunkScores()
    val bytes = byteArrayOf(0, -1, 127, -128)
    val blob = BlobValue(Stamp(Long.MIN_VALUE, Long.MAX_VALUE), bytes, emptyList())
    val same = BlobValue(Stamp(Long.MIN_VALUE, Long.MAX_VALUE), bytes.copyOf(), emptyList())
    check(blob == same && blob.hashCode() == same.hashCode())
    check(blob.toString().contains("[0, -1, 127, -128]"))
    check(blob.copy(id = byteArrayOf(1)) != blob)
    check(blob.copy(stamp = blob.stamp.copy(secs = 9)) != blob)
    check(blobValueEcho(blob) == blob)
    val (stamp, id) = blob
    check(stamp == blob.stamp && id.contentEquals(bytes))
    val unsigned = Unsigned(255, 65535, 4294967295L, ULong.MAX_VALUE, null)
    val min128 = BigInteger.ONE.shiftLeft(127).negate()
    val max128 = BigInteger.ONE.shiftLeft(128).subtract(BigInteger.ONE)
    val envelope = Envelope("héllo\u0000世界", blob, unsigned, true, 0x10ffff, min128, max128)
    val invalidStorage = io.prebindgen.covertest.storage.storageNew()
    invalidData { dataWithStorage(invalidStorage, envelope.copy(code = 0xd800)) }
    check(invalidStorage.isClosed)
    val storage = io.prebindgen.covertest.storage.storageNew()
    dataWithStorage(storage, envelope).close()
    check(storage.isClosed)
    val constructed = dataEnvelopeConstructed(blob)
    check(constructed.blob == blob && constructed.label == "from blob")
    val returned = dataEnvelopeEcho(envelope)
    check(returned == envelope && returned.hashCode() == envelope.hashCode())
    check(returned.blob.id !== bytes) // bytes are copied through Rust/JNI
    check(dataEnvelopeEcho(envelope.copy(label = "", enabled = false, code = 0)) == envelope.copy(label = "", enabled = false, code = 0))
    invalidData { dataEnvelopeEcho(envelope.copy(unsigned = unsigned.copy(byte = 256))) }
    invalidData { dataEnvelopeEcho(envelope.copy(code = 0xd800)) }
    invalidData { dataEnvelopeEcho(envelope.copy(signed = min128.subtract(BigInteger.ONE))) }
    invalidData { dataEnvelopeEcho(envelope.copy(wide = max128.add(BigInteger.ONE))) }
    // Each selected arm uses the same data class differently; inactive arms are
    // not read, and can contain null/invalid values without failing conversion.
    check(blobValueSelected(0, blob, 0, null) == blob)
    check(blobValueSelected(1, null, 19, bytes) == BlobValue(Stamp(19, 0), bytes, emptyList()))
    invalidData { blobValueSelected(2, null, 0, null) }
    invalidData { blobValueSelected(0, null, 0, null) }
    var errors = 0
    val fallback = blobValueSelected(0, null, 0, null) { errors++; blob }
    check(errors == 1 && fallback === blob)
    val failureOnRead = IllegalArgumentException("unexpected list access")
    val unreadable = blob.copy(chunks = object : AbstractList<ByteArray>() {
        override val size: Int get() = throw failureOnRead
        override fun get(index: Int): ByteArray = throw failureOnRead
    })
    val selected = blobValueSelected(1, unreadable, 19, bytes) { error("unexpected binding error: $it") }
    check(selected == BlobValue(Stamp(19, 0), bytes, emptyList()))
    // User list failures must propagate without going through binding validation.
    val readResult = runCatching { blobValueSelected(0, unreadable, 0, null) { errors++; blob } }
    check(readResult.exceptionOrNull() === failureOnRead && errors == 1)
    println("Kotlin selector fallback and inactive list PASS")
    // Even invalid, unselected class fields must not be decoded.
    val primitives = dataPrimitivesZero().copy(i8v = Byte.MIN_VALUE, i16v = Short.MIN_VALUE,
        i32v = Int.MIN_VALUE, i64v = Long.MIN_VALUE, i128v = min128, isizev = -123L, usizev = 456UL,
        u8v = 255, u16v = 65535, u32v = 4294967295L, u64v = ULong.MAX_VALUE,
        u128v = max128, f32v = -0.0f, f64v = Double.POSITIVE_INFINITY,
        boolv = true, charv = 0x10ffff)
    check(dataPrimitivesEcho(0, primitives) == primitives)
    check(dataPrimitivesEcho(1, null) == dataPrimitivesZero())
    check(dataPrimitivesEcho(1, primitives.copy(u8v = 999)) == dataPrimitivesZero())
    invalidData { dataPrimitivesEcho(0, null) }
    invalidData { dataPrimitivesEcho(0, primitives.copy(u8v = 999)) }
    blobValueViews(blob) { first, second, projected ->
        check(first == blob && second == blob && projected == blob)
        check(first.id !== second.id)
    }
    val failure = IllegalStateException("data builder failure")
    try {
        blobValueViews(blob) { _, _, _ -> throw failure }
        error("expected builder exception")
    } catch (caught: IllegalStateException) { check(caught === failure) }
    check(blobValueEcho(blob) == blob)
    val nan = DataFloats(bytes, Float.NaN, Double.NaN)
    check(dataFloatsEcho(nan) == nan)
    check(nan == nan.copy(bytes = bytes.copyOf()))
    check(nan.hashCode() == nan.copy(bytes = bytes.copyOf()).hashCode())
    val zero = DataFloats(bytes, 0.0f, 0.0)
    val negative = DataFloats(bytes.copyOf(), -0.0f, -0.0)
    check(zero != negative)
    check(dataFloatsEcho(negative) == negative)
}

package io.prebindgen.covertest

import io.prebindgen.covertest.collections.*
import io.prebindgen.covertest.enums.Code
import io.prebindgen.covertest.resources.ownedResourceDrops
import io.prebindgen.covertest.resources.ownedResourceId
import java.lang.reflect.InvocationTargetException

private fun collectionInvalid(action: () -> Unit) {
    try { action() } catch (_: IllegalArgumentException) { return }
    error("expected collection validation failure")
}

private fun checkBorrowedPayloads(ids: List<Long>, expected: Long) {
    val rows = ids.mapIndexed { index, id -> Payload(id, index, index + 0.5, index % 2 == 0) }
    val before = rows.map { it.copy() }
    val slice = sliceIdSum(rows)
    check(rows == before)
    val vector = refVecIdSum(rows)
    check(rows == before)
    check(slice == expected && vector == expected && slice == vector) {
        "IDs $ids expected $expected, got slice=$slice and vector=$vector"
    }
}

fun checkCollections() {
    // Compare automatic packing with the explicit object-row binding below.
    val wideMin = java.math.BigInteger.ONE.shiftLeft(127).negate()
    val rawRows = listOf(
        SequenceScalars(true, Byte.MIN_VALUE, Short.MIN_VALUE, Int.MIN_VALUE,
            Long.MIN_VALUE, Float.NEGATIVE_INFINITY, -0.0, wideMin, "x\u0000世界"),
        SequenceScalars(false, Byte.MAX_VALUE, Short.MAX_VALUE, Int.MAX_VALUE,
            Long.MAX_VALUE, Float.NaN, Double.POSITIVE_INFINITY,
            wideMin.negate().subtract(java.math.BigInteger.ONE), null))
    check(collectionScalarsBoxed(rawRows, 0.0) == rawRows)
    check(collectionScalars(rawRows, 0.0) == rawRows)
    check(collectionScalars(emptyList(), 0.0).isEmpty())
    check(collectionScalars(rawRows.take(1), 0.0) == rawRows.take(1))
    val mixedRows = List(16) { i ->
        rawRows[i % 2].copy(number = i, text = when (i % 3) {
            0 -> null
            1 -> ""
            else -> "é世界\u0000🦀$i"
        })
    }
    val seen = IntArray(mixedRows.size)
    val once = object : AbstractList<SequenceScalars>() {
        override val size get() = mixedRows.size
        override fun get(index: Int): SequenceScalars {
            check(++seen[index] == 1)
            return mixedRows[index]
        }
    }
    check(collectionScalars(once, 0.0) == mixedRows)
    check(seen.all { it == 1 })
    // Fail after earlier rows were packed, then reuse the wrapper.
    val invalid = mixedRows.dropLast(1) + mixedRows.last().copy(text = "\uD800")
    var failures = 0
    check(collectionScalars(invalid, 0.0) { message ->
        check(message?.contains("UTF-16") == true)
        failures++
        rawRows
    } === rawRows)
    check(failures == 1)
    collectionInvalid { collectionScalars(invalid, 0.0) }
    check(collectionScalars(mixedRows, 0.0) == mixedRows)
    check(collectionScalarsFold(rawRows, 0.0, emptyList<SequenceScalars>()) { a, v -> a + v } == rawRows)
    val unsigned = listOf(java.math.BigInteger.ZERO, java.math.BigInteger.ONE.shiftLeft(128).subtract(java.math.BigInteger.ONE))
    check(collectionU128(unsigned) == unsigned)
    check(collectionU128Fold(unsigned, emptyList<java.math.BigInteger>()) { a, v -> a + v } == unsigned)
    collectionNumbers { values, tag -> check(values == listOf(7L, 9L) && tag == 42L) }
    val throwResult = ResultFailureHandler<Nothing> { code -> throw java.io.IOException("failure $code 世界") }
    val numbers = listOf(Long.MIN_VALUE, 0L, Long.MAX_VALUE)
    check(collectionI64(numbers) == numbers)
    check(collectionI64(emptyList()).isEmpty())
    check(collectionSlice(numbers) == numbers)
    check(collectionBorrow(numbers) == numbers)
    val text = listOf("", "héllo 世界", "embedded\u0000nul")
    check(collectionText(text) == text)
    val bytes = listOf(byteArrayOf(), byteArrayOf(0, -1, 127))
    val byteResult = collectionBytes(bytes)
    check(bytes.indices.all { bytes[it].contentEquals(byteResult[it]) })
    val nested = listOf(numbers, emptyList(), listOf(7L))
    check(collectionNested(nested) == nested)
    check(collectionOptions(listOf(null, Long.MIN_VALUE, null, Long.MAX_VALUE), 0) == listOf(null, Long.MIN_VALUE, null, Long.MAX_VALUE))
    check(collectionOptionalItems(null) == null)
    check(collectionOptionalItems(emptyList()) == emptyList<Long?>())
    val mixed = listOf(null, Long.MIN_VALUE, 0L, null, Long.MAX_VALUE)
    check(collectionOptionalItems(mixed) == mixed)
    var mixedCalls = 0
    check(collectionOptionalItemsFold(null, 12L) { a, v -> mixedCalls++; a + (v ?: 1L) } == null)
    check(collectionOptionalItemsFold(emptyList(), 12L) { a, v -> mixedCalls++; a + (v ?: 1L) } == 12L)
    check(mixedCalls == 0)
    check(collectionOptionalItemsFold(mixed, emptyList<Long?>()) { a, v -> a + v } == mixed)
    check(collectionOptional(null) == null)
    check(collectionOptional(emptyList()) == emptyList<Long>())
    check(collectionOptional(numbers) == numbers)
    check(collectionEnum(listOf(Code.Bottom, Code.Seven, Code.Top)) == listOf(Code.Bottom, Code.Seven, Code.Top))
    check(collectionProbe(listOf(0, 65, 0x10ffff), "") == listOf(0, 65, 0x10ffff))
    collectionInvalid { collectionProbe(listOf(65, 0xd800), "") }
    check(collectionResult(numbers, true, onError = throwResult) == numbers)
    try { collectionResult(numbers, false, onError = throwResult); error("expected domain error") } catch (_: java.io.IOException) {}
    checkBorrowedPayloads(listOf(1, 2), 3)
    checkBorrowedPayloads(emptyList(), 0)
    checkBorrowedPayloads(listOf(-7, 7, 7), 7)
    checkBorrowedPayloads(listOf(4_294_967_297L), 4_294_967_297L)

    val storage = io.prebindgen.covertest.storage.storageNew()
    check(storageGetVec(storage) == null)
    val payloads = listOf(Payload(5, 2, 1.5, true), Payload(9, -1, -2.0, false))
    storagePutSlice(storage, payloads)
    check(storageGetVec(storage) == payloads)
    storage.close()

    var nullRouted = false
    check(collectionHandles(listOf(invalidJavaNull()), 65, 0,
        onBindingError = JniErrorHandler { nullRouted = true; emptyList() },
        onError = throwResult).isEmpty())
    check(nullRouted)
    var aliasRouted = false
    val aliasProbe = collectionResourceNew(99)
    check(collectionHandles(listOf(aliasProbe, aliasProbe), 65, 0,
        onBindingError = JniErrorHandler { aliasRouted = true; emptyList() },
        onError = throwResult).isEmpty())
    check(aliasRouted && !aliasProbe.isClosed)
    // Allocate the valid prefix before freeing the later owner: otherwise its
    // address can be reused and Kotlin rejects duplicate identities before JNI.
    val liveWithClosed = collectionResourceNew(103)
    aliasProbe.close()
    var closedRouted = false
    check(collectionHandles(listOf(aliasProbe), 65, 0,
        onBindingError = JniErrorHandler { closedRouted = true; emptyList() },
        onError = throwResult).isEmpty())
    check(closedRouted)
    // A closed later owner can fail after Rust consumed the valid prefix.
    val beforeClosedValidation = ownedResourceDrops()
    collectionInvalid { collectionHandles(listOf(liveWithClosed, aliasProbe), 65, 0, onError = throwResult) }
    check(liveWithClosed.isClosed)
    check(ownedResourceDrops() == beforeClosedValidation + 1uL)
    liveWithClosed.close()
    check(ownedResourceDrops() == beforeClosedValidation + 1uL)
    val same = collectionResourceNew(42)
    val sameAlias = io.prebindgen.covertest.resources.OwnedResource(same.raw)
    val unreadAliasTest = collectionResourceNew(43)
    collectionInvalid { collectionHandles(listOf(same, sameAlias, unreadAliasTest), 65, 0, onError = throwResult) }
    check(!same.isClosed && !sameAlias.isClosed && !unreadAliasTest.isClosed)
    sameAlias.markConsumed(); same.close()
    check(ownedResourceId(unreadAliasTest) == 43L)
    unreadAliasTest.close()
    val start = ownedResourceDrops()
    val invalidScalar = listOf(collectionResourceNew(1), collectionResourceNew(2))
    collectionInvalid { collectionHandles(invalidScalar, 0xd800, 0, onError = throwResult) }
    check(invalidScalar.all { it.isClosed })
    val repeated = collectionResourceNew(1)
    val unread = collectionResourceNew(2)
    collectionInvalid { collectionHandles(listOf(repeated, repeated, unread), 65, 0, onError = throwResult) }
    check(!repeated.isClosed && !unread.isClosed && ownedResourceId(unread) == 2L)
    repeated.close(); unread.close()
    val crossParameter = listOf(collectionResourceNew(1), collectionResourceNew(2))
    collectionInvalid { collectionAlias(crossParameter, crossParameter[1]) }
    check(crossParameter.none { it.isClosed })
    crossParameter.forEach { it.close() }
    val handles = listOf(collectionResourceNew(1), collectionResourceNew(2))
    check(collectionResourceIds(listOf(handles[0], handles[0])) == listOf(1L, 1L))
    check(handles.none { it.isClosed })
    val moved = collectionHandles(handles, 65, 0, onError = throwResult)
    check(handles.all { it.isClosed })
    check(moved.map(::ownedResourceId) == listOf(1L, 2L))
    moved.forEach { it.close() }
    for (mode in listOf(1, 2)) {
        val inputs = listOf(collectionResourceNew(3), collectionResourceNew(4))
        try { collectionHandles(inputs, 65, mode, onError = throwResult); error("expected collection failure") }
        catch (_: java.io.IOException) { check(mode == 1) }
        catch (_: IllegalArgumentException) { check(mode == 2) }
        check(inputs.all { it.isClosed })
        inputs.forEach { it.close() }
    }
    check(ownedResourceDrops() == start + 14uL)
    val panicStart = ownedResourceDrops()
    val pending = (1L..3L).map(::collectionResourceNew)
    collectionInvalid { collectionConstructAll(pending) }
    check(pending.take(2).all { it.isClosed } && !pending[2].isClosed)
    check(ownedResourceDrops() == panicStart + 2uL)
    pending[2].close()
    collectionInvalid { collectionMakeItems() }
    check(ownedResourceDrops() == panicStart + 6uL)
    var escaped: List<io.prebindgen.covertest.resources.OwnedResource>? = null
    val failure = IllegalStateException("collection builder failure")
    try {
        collectionBundle { values, tag ->
            check(tag == 42L)
            escaped = values
            throw failure
        }
    } catch (caught: IllegalStateException) { check(caught === failure) }
    check(checkNotNull(escaped).all { it.isClosed })
    check(ownedResourceDrops() == panicStart + 9uL)
    check(collectionOptionalHandles(null) == null)
    check(collectionOptionalHandles(emptyList()) == emptyList<Any>())
    val optionalHandle = collectionResourceNew(10)
    checkNotNull(collectionOptionalHandles(listOf(optionalHandle))).single().close()
    check(optionalHandle.isClosed)
    val nestedHandle = collectionResourceNew(11)
    collectionInvalid { collectionNestedHandles(listOf(listOf(nestedHandle), listOf(nestedHandle))) }
    check(!nestedHandle.isClosed && ownedResourceId(nestedHandle) == 11L)
    nestedHandle.close()
    check(nestedHandle.isClosed)

    val nestedStart = ownedResourceDrops()
    val nestedLive = collectionResourceNew(12)
    val nestedRows = collectionNestedHandles(listOf(emptyList(), listOf(nestedLive)))
    check(nestedLive.isClosed)
    check(nestedRows.size == 2 && nestedRows[0].isEmpty())
    val nestedOwner = nestedRows[1].single()
    nestedLive.close()
    nestedLive.close()
    check(ownedResourceDrops() == nestedStart)
    check(!nestedOwner.isClosed && ownedResourceId(nestedOwner) == 12L)
    nestedOwner.close()
    check(nestedOwner.isClosed && ownedResourceDrops() == nestedStart + 1uL)
    nestedOwner.close()
    check(ownedResourceDrops() == nestedStart + 1uL)

    // Large dynamic handle lists retain serialization and ownership semantics.
    val many = List(4000) { collectionResourceNew(it.toLong()) }
    collectionHandles(many, 65, 0, onError = throwResult).forEach { it.close() }
    check(many.all { it.isClosed })
    // A mutable/custom input list is read once, before locks are chosen.
    val first = collectionResourceNew(7)
    val second = collectionResourceNew(8)
    var reads = 0
    val changing = object : AbstractList<io.prebindgen.covertest.resources.OwnedResource>() {
        override val size: Int get() = 1
        override fun get(index: Int) = if (reads++ == 0) first else second
    }
    val snapshot = collectionHandles(changing, 65, 0, onError = throwResult)
    check(reads == 1 && first.isClosed && !second.isClosed)
    check(ownedResourceId(snapshot.single()) == 7L)
    snapshot.single().close(); second.close()
    check(collectionI64(List(20000) { it.toLong() }).size == 20000)

    // Typed domain errors reuse collection projections and scope every owned element.
    val errorStart = ownedResourceDrops()
    var errorResources: List<io.prebindgen.covertest.resources.OwnedResource>? = null
    collectionFail(onError = CollectionErrorHandler { resources, codes ->
        check(resources.map(::ownedResourceId) == listOf(71L, 72L))
        check(codes == listOf(listOf(7L, 9L), emptyList<Long>()))
        errorResources = resources
    })
    check(checkNotNull(errorResources).all { it.isClosed })
    check(ownedResourceDrops() == errorStart + 2uL)
    val handlerFailure = IllegalStateException("collection error callback")
    try {
        collectionFail(onError = CollectionErrorHandler<Unit> { resources, _ ->
            check(resources.size == 2)
            throw handlerFailure
        })
        error("callback did not throw")
    } catch (caught: IllegalStateException) { check(caught === handlerFailure) }
    check(ownedResourceDrops() == errorStart + 4uL)
    var retained: io.prebindgen.covertest.resources.OwnedResource? = null
    collectionFail(onError = CollectionErrorHandler { resources, _ -> retained = resources.first().take() })
    check(ownedResourceId(checkNotNull(retained)) == 71L)
    check(ownedResourceDrops() == errorStart + 5uL)
    retained!!.close()
    check(ownedResourceDrops() == errorStart + 6uL)

    // Exercise raw JNI validation, including an invalid but inactive payload.
    val native = Class.forName("io.prebindgen.covertest.JNINative")
    val rawScalars = native.declaredMethods.single {
        it.parameterTypes.dropLast(1) == listOf(Array<Any?>::class.java, Double::class.javaPrimitiveType)
    }.also { it.isAccessible = true }
    val validRow = arrayOf<Any?>(true, 1.toByte(), 2.toShort(), 3, 4L, 5.0f, 6.0,
        byteArrayOf(7), "text")
    for (row in listOf(validRow, validRow.copyOf().also { it[8] = null })) {
        val packet = rawScalars.invokePacket(arrayOf<Any?>(row), 0.0)
        check(packet[0] == null && (packet[1] as ByteArray).isNotEmpty())
    }
    // Reject every wrong boxed class, and null for each non-reference field.
    // Reference nulls are checked later against the Rust domain: wide is
    // required, whereas the optional text null must remain valid.
    for (index in validRow.indices) {
        for (bad in listOf<Any?>(Any(), null)) {
            if (index == 8 && bad == null) continue
            val row = validRow.copyOf().also { it[index] = bad }
            val packet = rawScalars.invokePacket(arrayOf<Any?>(row), 0.0)
            check(packet[0] is String) { "invalid raw field $index was accepted" }
        }
    }
    fun method(second: Class<*>) = native.declaredMethods.single {
        it.parameterTypes.dropLast(1) == listOf(Array<Any?>::class.java, second)
    }.also { it.isAccessible = true }
    val probe = method(String::class.java)
    for (bad in listOf(null, arrayOf<Any?>(), arrayOf<Any?>(null), arrayOf<Any?>("bad"), arrayOf<Any?>(0xd800))) {
        collectionInvalid {
            try {
                val packet = probe.invokePacket(arrayOf<Any?>(bad), "")
                check(packet[0] is String)
                throw IllegalArgumentException(packet[0] as String)
            }
            catch (e: InvocationTargetException) { throw e.cause!! }
        }
    }
    val optional = method(Short::class.javaPrimitiveType!!)
    optional.invokePacket( arrayOf<Any?>(arrayOf<Any?>(0, "ignored")), 0.toShort())
    collectionInvalid {
        try {
            val packet = optional.invokePacket(arrayOf<Any?>(arrayOf<Any?>(1, "invalid active")), 0.toShort())
            check(packet[0] is String)
            throw IllegalArgumentException(packet[0] as String)
        }
        catch (e: InvocationTargetException) { throw e.cause!! }
    }
}

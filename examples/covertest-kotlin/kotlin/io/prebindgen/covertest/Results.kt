package io.prebindgen.covertest

import io.prebindgen.covertest.results.*
import io.prebindgen.covertest.errors.StampError
import io.prebindgen.covertest.model.Stamp
import io.prebindgen.covertest.storage.storageNew
import io.prebindgen.covertest.options.optionResourceNew
import io.prebindgen.covertest.options.optionResourceId
import io.prebindgen.covertest.options.optionalTextInputLen
import io.prebindgen.covertest.resources.ownedResourceDrops
import io.prebindgen.covertest.enums.Code
import io.prebindgen.covertest.enums.Priority
import java.io.IOException
import io.prebindgen.covertest.ResultFailureHandler
import io.prebindgen.covertest.StringMessageHandler
import io.prebindgen.covertest.CResourceErrorHandler
import io.prebindgen.covertest.CRichErrorHandler

private inline fun <reified T : Throwable> resultFailure(message: String, action: () -> Unit) {
    try { action() } catch (failure: Throwable) {
        check(failure is T) { "expected ${T::class}, got $failure" }
        check(failure.message == message) { "unexpected message: ${failure.message}" }
        return
    }
    error("expected ${T::class}")
}

private fun checkStampRecovery() {
    val tag = byteArrayOf(1, 2)
    val expected = "stamp secs must be positive"

    for (secs in listOf(0L, -1L)) {
        var scoped: StampError? = null
        storageTryFromStamp(Stamp(secs, 0), tag,
            onBindingError = { error("unexpected binding error: $it") },
            onError = { message, handle ->
                check(scoped == null && message == expected)
                check(!handle.isClosed && handle.message() == message)
                scoped = handle
                storageNew()
            }).use { fallback ->
            check(checkNotNull(scoped).isClosed)
            check(storageLen(fallback) == 0L)
        }
    }

    // Decoding must fail first, even when the timestamp would also be rejected.
    for (badTag in listOf(byteArrayOf(1), byteArrayOf(1, 2, 3))) {
        for (secs in listOf(5L, 0L, -1L)) {
            var calls = 0
            storageTryFromStamp(Stamp(secs, 0), badTag,
                onBindingError = { message ->
                    check(message == "wrong fixed array length")
                    calls++
                    storageNew()
                },
                onError = { message, _ -> error("unexpected domain error: $message") }
            ).use { fallback ->
                check(calls == 1 && storageLen(fallback) == 0L)
            }
        }
    }

    lateinit var thrown: StampError
    resultFailure<IOException>(expected) {
        storageTryFromStamp(Stamp(0, 0), tag, onError = { message, handle ->
            thrown = handle
            check(handle.message() == message)
            throw IOException(message)
        }).close()
    }
    check(thrown.isClosed)

    lateinit var retained: StampError
    storageTryFromStamp(Stamp(-1, 0), tag, onError = { message, handle ->
        check(message == expected && handle.message() == message)
        retained = handle.take()
        check(handle.isClosed)
        storageNew()
    }).use { check(storageLen(it) == 0L) }
    retained.use { check(!it.isClosed && it.message() == expected) }
    check(retained.isClosed)

    storageTryFromStamp(Stamp(5, 0), tag,
        onBindingError = { error("unexpected binding error: $it") },
        onError = { message, _ -> error("unexpected domain error: $message") }
    ).use { check(storageLen(it) == 1L && storageContains(it, 5L)) }
}

fun checkResults() {
    val referenceMessage = "borrowed 世界"
    check(resultReferenceValue(true, referenceMessage, 65, onError = { error(it) }) == 42L)
    check(resultReferenceBorrow(true, referenceMessage, 65, onError = { error(it) }) == listOf(42L))
    check(resultReferenceValue(false, referenceMessage, 65, onError = {
        check(it == "value: $referenceMessage")
        // The mapper's borrowed source has already been copied across JNI.
        resultReferenceValue(true, "reentrant", 65, onError = { error(it) })
    }) == 42L)
    check(resultReferenceBorrow(false, referenceMessage, 65, onError = {
        check(it == "borrow: $referenceMessage"); listOf(17L)
    }) == listOf(17L))
    check(resultReferenceBorrowFold(true, referenceMessage, 65, 1L, onError = { error(it) }) { acc, value -> acc + value } == 43L)
    check(resultReferenceBorrowFold(false, referenceMessage, 65, 0L, onError = {
        check(it == "borrow: $referenceMessage"); 23L
    }) { _, _ -> error("success callback for Err") } == 23L)
    check(resultReferenceValue(false, referenceMessage, 0xd800,
        onBindingError = JniErrorHandler { 29L }, onError = { error("domain callback for binding failure") }) == 29L)
    check(resultReferenceBorrowFold(false, referenceMessage, 0xd800, 0L,
        onBindingError = JniErrorHandler { 31L }, onError = { error("domain callback for binding failure") }) { _, _ ->
        error("success callback for binding failure")
    } == 31L)
    io.prebindgen.covertest.storage.storageNew().use { storage ->
        storageSummaryHandle(storage).use { summary ->
            check(resultReferenceMut(summary, false, onError = {
                check(it == "mut: 1")
                val unlocked = java.util.concurrent.atomic.AtomicBoolean(false)
                val worker = Thread { synchronized(summary) { unlocked.set(true) } }.also { it.isDaemon = true; it.start() }
                worker.join(3000)
                check(!worker.isAlive && unlocked.get()) { "domain callback ran while the handle monitor was held" }
                resultReferenceMut(summary, true, onError = { error(it) })
            }) == 1L)
        }
    }
    check(resultUnitError(false, onError = { error("unexpected unit error") }) == 42L)
    check(resultUnitError(true, onError = { 17L }) == 17L)
    // The direct return and unit domain error share the same capture class.
    // Re-enter twice, unwind through all three frames, then reuse them.
    repeat(2) {
        resultFailure<IOException>("nested failure") {
            resultUnitError(true, onError = {
                resultUnitError(true, onError = {
                    check(resultUnitError(false, onError = { error("stale error") }) == 42L)
                    throw IOException("nested failure")
                })
            })
        }
        check(resultUnitError(false, onError = { error("stale error") }) == 42L)
    }
    // The getter's .name("code") survives preparation into the handler API.
    check(ResultFailureHandler<Long> { it }.run(code = 7L) == 7L)
    check(optionalTextInputLen(true, null, 0, onError = JniErrorHandler { 123L }) == 123L)
    val throwResult = ResultFailureHandler<Nothing> { code -> throw IOException("failure $code 世界") }
    val errorStart = resultErrorDrops()
    check(resultScalar(42, onError = throwResult) == 42L)
    resultFailure<IOException>("failure -7 世界") { resultScalar(-7, onError = throwResult) }
    resultUnit(true, onError = throwResult)
    resultFailure<IOException>("failure 1 世界") { resultUnit(false, onError = throwResult) }
    check(resultOptional(0, onError = throwResult) == null)
    check(resultOptional(1, onError = throwResult) == Code.Seven)
    resultFailure<IOException>("failure 2 世界") { resultOptional(2, onError = throwResult) }
    check(resultText(true, onError = throwResult) == "héllo 世界")
    resultFailure<IOException>("failure 3 世界") { resultText(false, onError = throwResult) }
    val record = resultRecord(true, onError = throwResult)
    check(record.priority == Priority.High && record.code == Code.MinusOne)
    resultFailure<IOException>("failure 4 世界") { resultRecord(false, onError = throwResult) }
    check(resultErrorDrops() == errorStart + 5uL)
    check(resultOther(true, onError = StringMessageHandler { error(it) }) == 42L)
    resultFailure<ResultExceptions.Nested>("other error") { resultOther(false, onError = StringMessageHandler { throw ResultExceptions.Nested(it) }) }
    storageTryWithLabel("label").close()
    resultFailure<IllegalStateException>("label must not be empty") { storageTryWithLabel("") }
    rejectNullPrecondition { storageTryWithLabel(invalidJavaNull()) }
    checkStampRecovery()

    val start = ownedResourceDrops()
    for (mode in listOf(0, 1, 2, 3)) {
        val invalid = checkNotNull(optionResourceNew(true))
        try { resultOwned(invalid, mode, 0xd800, onError = throwResult); error("invalid char accepted") }
        catch (_: IllegalArgumentException) {}
        check(invalid.isClosed)
        val value = checkNotNull(optionResourceNew(true))
        when (mode) {
            0 -> {
                val moved = resultOwned(value, mode, 65, onError = throwResult)
                check(value.isClosed && !moved.isClosed)
                check(optionResourceId(moved) == 77L)
                moved.close()
            }
            1 -> resultFailure<IOException>("failure 5 世界") { resultOwned(value, mode, 65, onError = throwResult) }
            else -> resultFailure<IllegalArgumentException>("Rust operation panicked") { resultOwned(value, mode, 65, onError = throwResult) }
        }
        check(value.isClosed)
        value.close() // acknowledgement prevents a second native free
    }
    check(ownedResourceDrops() == start + 8uL)
    check(resultErrorDrops() == errorStart + 7uL)
    // Typed callbacks can recover instead of throwing; success never invokes them.
    check(resultScalar(-11) { code -> -code } == 11L)
    check(resultScalar(-17, onError = ResultFailureHandler { code -> -code }) == 17L)
    check(resultUnit(false, onError = ResultFailureHandler { code -> check(code == 1L) }) == Unit)
    val fallback = checkNotNull(optionResourceNew(true))
    var nullBindingCalled = false
    rejectNullPrecondition { resultOwned(invalidJavaNull(), 0, 65, onError = throwResult,
        onBindingError = JniErrorHandler { nullBindingCalled = true; fallback }) }
    check(!nullBindingCalled && !fallback.isClosed)
    val closed = checkNotNull(optionResourceNew(true)); closed.close()
    check(resultOwned(closed, 0, 65, onError = throwResult,
        onBindingError = JniErrorHandler { check(it == "null or misaligned allocation pointer"); fallback }) === fallback)
    fallback.close()
    val borrowed = checkNotNull(optionResourceNew(true))
    check(resultOwned(borrowed, 0, 0xd800, onError = throwResult,
        onBindingError = JniErrorHandler {
            val checked = java.util.concurrent.atomic.AtomicBoolean(false)
            val worker = Thread { checked.set(synchronized(borrowed) { borrowed.isClosed }) }.also { it.isDaemon = true; it.start() }
            worker.join(3000)
            check(!worker.isAlive && checked.get()) { "binding callback ran while the handle monitor was held" }
            borrowed
        }) === borrowed)
    check(borrowed.isClosed)
    borrowed.close()
    check(cResultLateNiche(false, onError = CResultErrorHandler { _, _ -> "error" }) { _, _ -> "success" } == "success")
    check(cResultLateNiche(true, onError = CResultErrorHandler { code, message -> "$code:$message" }) { _, _ -> "success" } == "8:late niche")
    val beforeErrorHandle = ownedResourceDrops()
    var scoped: io.prebindgen.covertest.resources.OwnedResource? = null
    var retained: io.prebindgen.covertest.resources.OwnedResource? = null
    cResultResourceError(true, onError = CResourceErrorHandler { resource, message ->
        check(optionResourceId(resource) == 91L && message == "resource error")
        scoped = resource
    })
    check(scoped!!.isClosed && ownedResourceDrops() == beforeErrorHandle + 1uL)
    cResultResourceError(true, onError = CResourceErrorHandler { resource, _ -> retained = resource.take() })
    check(!retained!!.isClosed && optionResourceId(retained!!) == 91L)
    retained!!.close()
    val original = IOException("callback identity")
    try { cResultResourceError(true, onError = CResourceErrorHandler { _, _ -> throw original }); error("callback did not throw") }
    catch (failure: IOException) { check(failure === original) }
    check(ownedResourceDrops() == beforeErrorHandle + 3uL)
    cResultErrorDrop(onError = CDropErrorHandler { resource -> check(optionResourceId(resource) == 12L) })
    check(ownedResourceDrops() == beforeErrorHandle + 4uL)
    for (present in listOf(false, true)) cResultRichError(present, onError = CRichErrorHandler { kind, message ->
        check(kind == Code.Seven)
        check(message == if (present) "rich error" else null)
    })
    resultFailure<IOException>("original") { ResultRuntimeProbe.pendingException() }
}

internal object ResultRuntimeProbe {
    @JvmStatic external fun pendingException()
}

class ResultExceptions {
    class Nested(message: String) : RuntimeException(message)
}

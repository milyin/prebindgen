package io.prebindgen.covertest

import io.prebindgen.covertest.resources.*

private fun withResourceBundle(block: (ResourceBundle) -> Unit) {
    val bundle = resourceBundleNew()
    bundle.pair.first.use {
        bundle.pair.second.use {
            bundle.tail.use { block(bundle) }
        }
    }
}

fun checkOwnedRecords() {
    val cloneStart = projectionClones()
    val dropStart = projectionDrops()
    val borrowedPair = projectionPairBorrowed()
    check(projectionClones() == cloneStart + 2uL)
    check(projectionDrops() == dropStart + 2uL)
    borrowedPair.first.close(); borrowedPair.second.close()
    check(projectionDrops() == dropStart + 4uL)
    val ownedPair = projectionPairOwned()
    check(projectionClones() == cloneStart + 2uL)
    check(projectionDrops() == dropStart + 4uL)
    ownedPair.first.close(); ownedPair.second.close()
    check(projectionDrops() == dropStart + 6uL)
    val mixedPair = projectionPairMixed()
    check(projectionClones() == cloneStart + 3uL)
    check(projectionDrops() == dropStart + 7uL)
    mixedPair.first.close(); mixedPair.second.close()
    check(projectionDrops() == dropStart + 9uL)
    var movedView: ProjectionPair? = null
    var clonedView: ProjectionPair? = null
    val viewFailure = IllegalStateException("mixed delivery")
    try {
        projectionPairViews { moved, cloned ->
            movedView = moved; clonedView = cloned
            check(moved.first !== cloned.first)
            throw viewFailure
        }
        error("expected mixed delivery failure")
    } catch (e: IllegalStateException) { check(e === viewFailure) }
    check(checkNotNull(movedView).first.isClosed && checkNotNull(movedView).second.isClosed)
    check(checkNotNull(clonedView).first.isClosed && checkNotNull(clonedView).second.isClosed)
    check(projectionClones() == cloneStart + 5uL)
    check(projectionDrops() == dropStart + 13uL)

    // Default owned callback records move their handle fields without cloning.
    val callbackClones = projectionClones()
    val callbackDrops = projectionDrops()
    var callbackCalls = 0
    var callbackOwner: ProjectionHandle? = null
    projectionPairCallback({ pair ->
        callbackCalls++
        check(!pair.first.isClosed && !pair.second.isClosed)
        callbackOwner = pair.first.take()
    })
    check(callbackCalls == 1 && projectionClones() == callbackClones)
    check(projectionDrops() == callbackDrops + 1uL)
    check(!checkNotNull(callbackOwner).isClosed)
    callbackOwner!!.close()
    check(projectionDrops() == callbackDrops + 2uL)

    // Only the payload crosses JNI. Keep it alive while counting Rust stack drops.
    for (withStack in listOf(false, true)) {
        val expectedDrops = ownedResourceDrops() + if (withStack) 1uL else 0uL
        var calls = 0
        var retained: OwnedResource? = null
        sampleEmit(withStack, { payload ->
            calls++
            retained = payload.take()
        })
        checkNotNull(retained).use { payload ->
            check(calls == 1 && ownedResourceId(payload) == 42L)
            check(ownedResourceDrops() == expectedDrops)
        }
        check(ownedResourceDrops() == expectedDrops + 1uL)
        checkSampleDeliveries(withStack)
        repeat(2) {
            checkReplyResult(withStack, ok = true, withAttachment = false)
            checkReplyResult(withStack, ok = true, withAttachment = true)
            checkReplyResult(withStack, ok = false, withAttachment = false)
            checkSelectiveRetention(withStack, ok = true)
            checkSelectiveRetention(withStack, ok = false)
        }
    }

    checkHeldReply(ok = true, withAttachment = false)
    checkHeldReply(ok = true, withAttachment = true)
    checkHeldReply(ok = false, withAttachment = false)

    // A production-style empty field override omits and drops a Rust-owned member.
    val omittedBefore = ownedResourceDrops()
    check(apiRecordNew() == 7L)
    check(ownedResourceDrops() == omittedBefore + 3uL)
    check(apiRecordViews { count, label -> check(label == "api record"); count } == 7L)
    check(ownedResourceDrops() == omittedBefore + 6uL)
    check(apiRecordRowsFold(0L) { sum, count, label -> check(label == "api record"); sum + count } == 14L)
    check(ownedResourceDrops() == omittedBefore + 12uL)

    checkBundleCleanup(null)
    checkBundleCleanup(IllegalStateException("after delivery"))

    val before = ownedResourceDrops()
    // Observation runs before decomposition, even though the owned view is first.
    io.prebindgen.covertest.resourceViews.resourceBundleViews { owned, label ->
        check(label == owned.label)
        owned.pair.first.close(); owned.pair.second.close(); owned.tail.close()
    }
    check(ownedResourceDrops() == before + 3uL)

    // A throwing Kotlin delivery callback closes every nested handle once.
    var escaped: ResourceBundle? = null
    val failure = IllegalStateException("delivery failed")
    try {
        io.prebindgen.covertest.resourceViews.resourceBundleViews { owned, _ ->
            escaped = owned
            owned.pair.first.close() // rollback must tolerate an already closed member
            throw failure
        }
        error("expected failure")
    } catch (caught: IllegalStateException) { check(caught === failure) }
    val failed = checkNotNull(escaped)
    check(failed.pair.first.isClosed && failed.pair.second.isClosed && failed.tail.isClosed)
    failed.tail.close()
    check(ownedResourceDrops() == before + 6uL)

    // Type-wide owned policy, separately from resourceBundleNew's field override.
    val defaultBundle = resourceBundleDefault()
    check(defaultBundle.details.bytes.contentEquals(byteArrayOf(1, 2, 3)))
    defaultBundle.pair.first.close(); defaultBundle.pair.second.close(); defaultBundle.tail.close()
    check(ownedResourceDrops() == before + 9uL)
    // Consuming accessor plus per-field expansion overrides.
    resourceBundleFields { label, pair, tail, details ->
        check(label == "owned bundle" && details.f == 1.5f)
        check(ownedResourceId(pair.first) == 1L && ownedResourceId(tail) == 3L)
        pair.first.close(); pair.second.close(); tail.close()
    }
    check(ownedResourceDrops() == before + 12uL)
}

private fun checkSampleDeliveries(withStack: Boolean) {
    val stacks = if (withStack) 1uL else 0uL
    val beforeStacks = ownedResourceDrops()
    val beforeClones = projectionClones()
    val beforeDrops = projectionDrops()
    var subscriberCalls = 0
    var moved: ZBytes? = null
    subscriberEmit(withStack, { payload: ZBytes ->
        subscriberCalls++
        moved = payload.take()
    })
    checkNotNull(moved).use { payload ->
        check(subscriberCalls == 1 && projectionClones() == beforeClones)
        check(ownedResourceDrops() == beforeStacks + stacks)
        check(projectionDrops() == beforeDrops && zBytesId(payload) == 42L)
    }
    check(projectionDrops() == beforeDrops + 1uL)

    for (present in listOf(false, true)) {
        val stackDrops = ownedResourceDrops()
        val clones = projectionClones()
        val drops = projectionDrops()
        var calls = 0
        var original: ZBytes? = null
        var retained: ZBytes? = null
        replyEmit(present, withStack, { payload ->
            calls++
            original = payload
            retained = payload?.take()
        })
        // Check outside the upcall because JNI reports and clears callback exceptions.
        check(calls == 1)
        if (present) {
            checkNotNull(retained).use { payload ->
                check(checkNotNull(original).isClosed)
                check(ownedResourceDrops() == stackDrops + stacks)
                check(projectionClones() == clones + 1uL && projectionDrops() == drops + 1uL)
                check(zBytesId(payload) == 42L)
            }
            check(projectionDrops() == drops + 2uL)
        } else {
            check(original == null && retained == null)
            check(ownedResourceDrops() == stackDrops)
            check(projectionClones() == clones && projectionDrops() == drops)
        }
    }
}

private fun checkReplyResult(withStack: Boolean, ok: Boolean, withAttachment: Boolean) {
    val expected = when {
        !ok -> listOf(null, null, 99L)
        withAttachment -> listOf(42L, 7L, null)
        else -> listOf(42L, null, null)
    }
    val count = expected.count { it != null }.toULong()
    val stacks = ownedResourceDrops()
    val clones = projectionClones()
    val drops = projectionDrops()
    var calls = 0
    var success: Boolean? = null
    var hasSample: Boolean? = null
    var retained = emptyList<ZBytes?>()
    replyResultEmit(ok, withAttachment, withStack, { isOk, present, payload, attachment, error ->
        calls++
        success = isOk
        hasSample = present
        retained = listOf(payload, attachment, error).map { it?.take() }
    })
    // The source has dropped. Read each independent owner before closing any of them.
    try {
        check(calls == 1 && success == ok && hasSample == (expected.first() != null))
        check(ownedResourceDrops() == stacks + if (ok && withStack) 1uL else 0uL)
        check(projectionClones() == clones + count && projectionDrops() == drops + count)
        check(retained.map { it?.let(::zBytesId) } == expected)
    } finally {
        retained.forEach { it?.close() }
    }
    check(projectionDrops() == drops + 2uL * count)
}

private fun takeReplyPayload(payload: ZBytes?, attachment: ZBytes?, errorPayload: ZBytes?): ZBytes? {
    payload.use {
        attachment.use {
            errorPayload.use { return payload?.take() }
        }
    }
}

private fun checkSelectiveRetention(withStack: Boolean, ok: Boolean) {
    val clones = projectionClones()
    val drops = projectionDrops()
    val stacks = ownedResourceDrops()
    var calls = 0
    var retained: ZBytes? = null
    var skipped: ZBytes? = null
    var dropsInCallback = 0uL
    replyResultEmit(ok, ok, withStack, { _, _, payload, attachment, error ->
        calls++
        skipped = if (ok) attachment else error
        retained = takeReplyPayload(payload, attachment, error)
        dropsInCallback = projectionDrops() - drops
    })
    retained.use { payload ->
        check(calls == 1 && checkNotNull(skipped).isClosed)
        // Only the skipped owner has dropped before control returns to Rust.
        check(dropsInCallback == 1uL)
        check(ownedResourceDrops() == stacks + if (ok && withStack) 1uL else 0uL)
        check(projectionClones() == clones + if (ok) 2uL else 1uL)
        check(projectionDrops() == drops + if (ok) 3uL else 2uL)
        if (ok) check(zBytesId(checkNotNull(payload)) == 42L) else check(payload == null)
    }
    check(projectionDrops() == drops + if (ok) 4uL else 2uL)
}

// Keep the second owner after closing its sibling. Count nested buffers for an
// arm getter, one buffer for a byte getter and no copies for an absent result.
private fun <T : NativeHandle> getTwice(buffers: ULong, get: () -> T?): T? {
    val clones = projectionClones()
    val drops = projectionDrops()
    val kept = get().use { first ->
        check((first != null) == (buffers != 0uL))
        check(projectionClones() == clones + buffers)
        get().also { second ->
            check((second != null) == (buffers != 0uL))
            if (first != null) check(first.address != checkNotNull(second).address)
            check(projectionClones() == clones + 2uL * buffers)
            check(projectionDrops() == drops)
        }
    }
    check(projectionDrops() == drops + buffers)
    return kept
}

private fun checkHeldReply(ok: Boolean, withAttachment: Boolean) {
    val attachments = if (ok && withAttachment) 1uL else 0uL
    val buffers = 1uL + attachments
    val clones = projectionClones()
    val drops = projectionDrops()
    heldReplyNew(ok, withAttachment).use { reply ->
        getTwice(if (ok) buffers else 0uL) { reply.heldReplyGetSample() }.use { sample ->
            getTwice(if (ok) 0uL else 1uL) { reply.heldReplyGetErr() }.use { error ->
                reply.close()
                check(projectionClones() == clones + 2uL * buffers)
                check(projectionDrops() == drops + 2uL * buffers)

                val payload = getTwice(1uL) {
                    sample?.heldSampleGetPayload() ?: checkNotNull(error).heldReplyErrorGetPayload()
                }
                checkNotNull(payload).use {
                    getTwice(attachments) { sample?.heldSampleGetAttachment() }.use { attachment ->
                        sample?.close()
                        error?.close()
                        check(projectionDrops() == drops + 4uL * buffers)
                        check(zBytesId(payload) == if (ok) 42L else 99L)
                        check(attachment?.let(::zBytesId) == if (ok && withAttachment) 7L else null)
                    }
                }
            }
        }
    }
    // One source, two copies nested in the arms and two returned by byte getters.
    check(projectionClones() == clones + 4uL * buffers)
    check(projectionDrops() == drops + 5uL * buffers)
}

private fun checkBundleCleanup(failure: IllegalStateException?) {
    val before = ownedResourceDrops()
    lateinit var copy: ResourceBundle
    try {
        withResourceBundle { bundle ->
            check(bundle.label == "owned bundle")
            check(bundle.details.bytes.contentEquals(byteArrayOf(1, 2, 3)))
            check(bundle.details.f == 1.5f && bundle.details.d == 2.5)
            check(ownedResourceId(bundle.pair.first) == 1L)
            check(ownedResourceId(bundle.pair.second) == 2L)
            check(ownedResourceId(bundle.tail) == 3L)
            check(ownedResourceDrops() == before)
            copy = bundle.copy(label = "shared handles")
            check(copy.pair === bundle.pair && copy.tail === bundle.tail)
            if (failure != null) throw failure
        }
        check(failure == null) { "expected caller failure" }
    } catch (caught: IllegalStateException) {
        if (caught !== failure) throw caught
    }
    check(copy.pair.first.isClosed && copy.pair.second.isClosed && copy.tail.isClosed)
    check(ownedResourceDrops() == before + 3uL)
    copy.tail.close()
    check(ownedResourceDrops() == before + 3uL)
}

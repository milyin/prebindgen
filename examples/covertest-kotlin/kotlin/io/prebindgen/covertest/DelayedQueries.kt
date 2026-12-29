package io.prebindgen.covertest

import io.prebindgen.covertest.resources.*

fun checkDelayedQueries() {
    checkQueryHandoff()
    for (payload in listOf(null, 42L)) {
        for (attachment in listOf(null, 7L)) {
            for (queryFirst in listOf(false, true)) {
                checkDelayedQuery(payload, attachment, queryFirst)
            }
        }
    }
}

private fun checkDelayedQuery(payload: Long?, attachment: Long?, queryFirst: Boolean) {
    val expected = listOf(payload, attachment)
    val count = expected.count { it != null }.toULong()
    val clones = projectionClones()
    val drops = projectionDrops()
    val queries = queryDrops()
    var calls = 0
    lateinit var query: Query
    lateinit var delivered: List<ZBytes?>
    queryEmit(payload != null, attachment != null, { p, a, q ->
        calls++
        delivered = listOf(p, a)
        query = q
    })

    // Check outside the upcall because JNI reports and clears callback exceptions.
    check(calls == 1 && !query.isClosed && queryDrops() == queries)
    check(projectionClones() == clones + count && projectionDrops() == drops)
    val fetched = listOf(query.queryGetPayload(), query.queryGetAttachment())
    check(projectionClones() == clones + 2uL * count && projectionDrops() == drops)
    val owners = (delivered + fetched).filterNotNull()
    check(owners.map { it.address }.distinct().size == owners.size)

    fun read(buffers: List<ZBytes?>) {
        check(buffers.map { it?.let(::zBytesId) } == expected)
    }
    if (queryFirst) {
        query.close()
        check(queryDrops() == queries + 1uL && projectionDrops() == drops + count)
        read(delivered)
        delivered.forEach { it?.close() }
        check(projectionDrops() == drops + 2uL * count)
        read(fetched)
        fetched.forEach { it?.close() }
    } else {
        read(fetched)
        fetched.forEach { it?.close() }
        check(projectionDrops() == drops + count)
        read(delivered)
        delivered.forEach { it?.close() }
        check(queryDrops() == queries && projectionDrops() == drops + 2uL * count)
        query.close()
    }
    check(queryDrops() == queries + 1uL && projectionDrops() == drops + 3uL * count)
}

private fun keepQuery(payload: ZBytes?, attachment: ZBytes?, query: Query, convert: () -> Unit): Query {
    query.use {
        payload.use { attachment.use { convert() } }
        return query.take()
    }
}

private fun checkQueryHandoff() {
    val clones = projectionClones()
    val drops = projectionDrops()
    val queries = queryDrops()
    val failure = IllegalStateException("expected query conversion failure")
    var caught: Throwable? = null
    var queued: Query? = null
    var calls = 0
    var closed = false
    val callback = QueryCallback { payload, attachment, query ->
        calls++
        try {
            queued = keepQuery(payload, attachment, query) {
                if (calls == 1) throw failure
            }
        } catch (e: Throwable) {
            caught = e
            throw e
        } finally {
            closed = payload?.isClosed == true && attachment?.isClosed == true && query.isClosed
        }
    }
    queryEmit(true, true, callback)
    check(calls == 1 && caught === failure && queued == null && closed)
    check(projectionClones() == clones + 2uL && projectionDrops() == drops + 4uL)
    check(queryDrops() == queries + 1uL)

    // Reuse the same callback. Discard both copies and defer reading the originals.
    queryEmit(true, true, callback)
    check(calls == 2 && closed && queryDrops() == queries + 1uL)
    check(projectionClones() == clones + 4uL && projectionDrops() == drops + 6uL)
    checkNotNull(queued).use { query ->
        checkNotNull(query.queryGetPayload()).use { check(zBytesId(it) == 42L) }
        checkNotNull(query.queryGetAttachment()).use { check(zBytesId(it) == 7L) }
    }
    check(projectionClones() == clones + 6uL && projectionDrops() == drops + 10uL)
    check(queryDrops() == queries + 2uL)
}

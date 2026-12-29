package io.prebindgen.covertest

import io.prebindgen.covertest.resources.*

private class MetadataCounts {
    private val keys = queryKeyClones()
    private val encodings = queryEncodingClones()
    private val keyDrops = queryKeyDrops()
    private val encodingDrops = queryEncodingDrops()

    fun expect(keyCopies: Int, encodingCopies: Int, keysReleased: Int, encodingsReleased: Int) {
        check(queryKeyClones() - keys == keyCopies.toULong())
        check(queryEncodingClones() - encodings == encodingCopies.toULong())
        check(queryKeyDrops() - keyDrops == keysReleased.toULong())
        check(queryEncodingDrops() - encodingDrops == encodingsReleased.toULong())
    }
}

private class Format(val id: Int?, val schema: ByteArray?)

fun checkDelayedQueries() {
    checkQueryHandoff()
    checkSelectiveReads()
    val formats = listOf(
        Format(null, null),
        Format(0, null),
        Format(65535, byteArrayOf()),
        Format(65535, byteArrayOf(0, -1, -128, 42)),
    )
    for (payload in listOf(null, 42L)) {
        for (attachment in listOf(null, 7L)) {
            for (format in formats) {
                for (policy in ReplyKeyExpr.entries) {
                    checkDelayedQuery(payload, attachment, format, policy, queryFirst = true)
                    checkDelayedQuery(payload, attachment, format, policy, queryFirst = false)
                }
            }
        }
    }
}

private fun checkDelayedQuery(
    payload: Long?, attachment: Long?, format: Format, policy: ReplyKeyExpr, queryFirst: Boolean,
) {
    val metadata = MetadataCounts()
    val present = if (format.id == null) 0 else 1
    val expected = listOf(payload, attachment)
    val count = expected.count { it != null }.toULong()
    val clones = projectionClones()
    val drops = projectionDrops()
    val queries = queryDrops()
    var calls = 0
    lateinit var query: Query
    lateinit var delivered: List<ZBytes?>
    lateinit var checkValues: () -> Unit
    val callback = QueryCallback { key, params, p, hasEncoding, id, schema, a, replies, q ->
        calls++
        delivered = listOf(p, a)
        query = q
        checkValues = {
            check(key == "a/b" && params == "x=1")
            check(hasEncoding == (format.id != null))
            check(id == format.id && schema.contentEquals(format.schema))
            check(replies == policy)
            check(replies.wireValue == if (policy == ReplyKeyExpr.Any) 0 else 1)
        }
    }
    queryEmit(payload != null, attachment != null, format.id, format.schema, policy, callback)

    // Check outside the upcall because JNI reports and clears callback exceptions.
    check(calls == 1 && !query.isClosed && queryDrops() == queries)
    check(projectionClones() == clones + count && projectionDrops() == drops)
    check(query.queryGetParameters() == "x=1" && query.queryGetAcceptsReplies() == policy)
    metadata.expect(0, 0, 0, 0)
    val key = query.queryGetKeyExpr()
    metadata.expect(1, 0, 0, 0)
    val encoding = query.queryGetEncoding()
    check((encoding != null) == (format.id != null))
    metadata.expect(1, present, 0, 0)
    val fetched = listOf(query.queryGetPayload(), query.queryGetAttachment())
    check(projectionClones() == clones + 2uL * count && projectionDrops() == drops)
    val owners = (delivered + fetched).filterNotNull()
    check(owners.map { it.address }.distinct().size == owners.size)

    fun read(buffers: List<ZBytes?>) {
        check(buffers.map { it?.let(::zBytesId) } == expected)
    }
    fun readKey() = key.use { check(it.keyexprAsStr() == "a/b") }
    fun readEncoding() = encoding?.use {
        check(it.encodingGetId() == format.id)
        check(it.encodingGetSchema().contentEquals(format.schema))
    }
    if (queryFirst) {
        query.close()
        check(queryDrops() == queries + 1uL && projectionDrops() == drops + count)
        metadata.expect(1, present, 1, present)
        readKey()
        metadata.expect(1, present, 2, present)
        readEncoding()
        read(delivered)
        delivered.forEach { it?.close() }
        check(projectionDrops() == drops + 2uL * count)
        read(fetched)
        fetched.forEach { it?.close() }
    } else {
        readEncoding()
        metadata.expect(1, present, 0, present)
        readKey()
        metadata.expect(1, present, 1, present)
        read(fetched)
        fetched.forEach { it?.close() }
        check(projectionDrops() == drops + count)
        read(delivered)
        delivered.forEach { it?.close() }
        check(queryDrops() == queries && projectionDrops() == drops + 2uL * count)
        query.close()
    }
    checkValues() // JVM values survive closing every native owner.
    metadata.expect(1, present, 2, 2 * present)
    check(queryDrops() == queries + 1uL && projectionDrops() == drops + 3uL * count)
}

private fun keepQuery(payload: ZBytes?, attachment: ZBytes?, query: Query, convert: () -> Unit): Query {
    query.use {
        payload.use { attachment.use { convert() } }
        return query.take()
    }
}

private fun checkQueryHandoff() {
    val metadata = MetadataCounts()
    val clones = projectionClones()
    val drops = projectionDrops()
    val queries = queryDrops()
    val failure = IllegalStateException("expected query conversion failure")
    var caught: Throwable? = null
    var queued: Query? = null
    var calls = 0
    var closed = false
    val callback = QueryCallback { _, _, payload, _, _, _, attachment, _, query ->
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
    queryEmit(true, true, 0, null, ReplyKeyExpr.Any, callback)
    check(calls == 1 && caught === failure && queued == null && closed)
    check(projectionClones() == clones + 2uL && projectionDrops() == drops + 4uL)
    check(queryDrops() == queries + 1uL)
    metadata.expect(0, 0, 1, 1)

    // Reuse the same callback. Discard both copies and defer reading the originals.
    queryEmit(true, true, 0, null, ReplyKeyExpr.Any, callback)
    check(calls == 2 && closed && queryDrops() == queries + 1uL)
    check(projectionClones() == clones + 4uL && projectionDrops() == drops + 6uL)
    metadata.expect(0, 0, 1, 1)
    checkNotNull(queued).use { query ->
        checkNotNull(query.queryGetPayload()).use { check(zBytesId(it) == 42L) }
        checkNotNull(query.queryGetAttachment()).use { check(zBytesId(it) == 7L) }
    }
    check(projectionClones() == clones + 6uL && projectionDrops() == drops + 10uL)
    check(queryDrops() == queries + 2uL)
    metadata.expect(0, 0, 2, 2)
}

private fun checkSelectiveReads() {
    val metadata = MetadataCounts()
    val queries = queryDrops()
    val clones = projectionClones()
    val drops = projectionDrops()
    fun receive(): Query {
        var queued: Query? = null
        queryEmit(false, false, 0, null, ReplyKeyExpr.MatchingQuery, { _, _, p, _, _, _, a, _, q ->
            queued = keepQuery(p, a, q) {}
        })
        return checkNotNull(queued)
    }

    // Only the requested copy survives the query.
    receive().use { it.queryGetKeyExpr() }.use { key ->
        metadata.expect(1, 0, 1, 1)
        check(key.keyexprAsStr() == "a/b")
    }
    metadata.expect(1, 0, 2, 1)
    receive().use { it.queryGetEncoding() }.use { encoding ->
        checkNotNull(encoding)
        check(encoding.encodingGetId() == 0 && encoding.encodingGetSchema() == null)
    }
    metadata.expect(1, 1, 3, 3)
    check(queryDrops() == queries + 2uL)
    check(projectionClones() == clones && projectionDrops() == drops)
}

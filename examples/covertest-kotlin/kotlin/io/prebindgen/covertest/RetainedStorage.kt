package io.prebindgen.covertest

fun checkRetainedStorageHandler() {
    val originals = mutableListOf<Storage>()
    val lengths = mutableListOf<Long>()
    var taken: Storage? = null
    val handler = storageHandlerNew({ storage ->
        originals += storage
        lengths += storageLen(storage)
        when (originals.size) {
            2 -> error("expected retained Storage callback failure")
            3 -> taken = storage.take()
        }
    })
    try {
        handler.use {
            // JNI reports and clears callback exceptions. Assert after each emit.
            listOf(5L, 0L, 7L, 2L).forEachIndexed { index, length ->
                storageEmit(length, handler)
                check(originals.size == index + 1 && originals[index].isClosed)
                check(lengths[index] == length)
            }
        }
        check(handler.isClosed)
        handler.close()
        val owner = checkNotNull(taken)
        check(!owner.isClosed && storageLen(owner) == 7L)
    } finally {
        taken?.close()
    }
    check(checkNotNull(taken).isClosed)
    val rejected = runCatching { storageEmit(1L, handler) }.exceptionOrNull()
    check(rejected is IllegalArgumentException)
    check(originals.size == 4)
}

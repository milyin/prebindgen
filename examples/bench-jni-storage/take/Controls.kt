// Prepend the imports from the corresponding compiled Bench.kt.
private fun fail(message: String?): Nothing = error(message ?: "native error")
private val handler = JniErrorHandler<Nothing> { fail(it) }

private inline fun sample(pass: Int, name: String, n: Int, body: (Int) -> Unit) {
    val start = System.nanoTime()
    repeat(n, body)
    val elapsed = System.nanoTime() - start
    if (pass >= 0) println("$name,$elapsed")
}

fun main(args: Array<String>) {
    val checkOnly = args.single() == "check"
    val count = if (checkOnly) 2 else 16000
    val rows = listOf(null, "hello, payload").map { Payload(42L, 7, 3.5, true, it) }
    storageNew(handler).use { storage ->
        bench.ownedNew(42L, ::fail).use { owner ->
            for (pass in -10 until (if (checkOnly) 0 else 9)) {
                for (i in if (pass % 2 == 0) 0..1 else 1 downTo 0) {
                    val tag = if (i == 0) "null" else "text"
                    val p = rows[i]
                    storagePutByTake(storage, p, handler)
                    sample(pass, "take-$tag", count) { storagePutByTake(storage, p, handler) }
                    check(storageGet(storage, handler) == p)
                    sample(pass, "read-$tag", count) { storagePutByRead(storage, p, handler) }
                    check(storageGet(storage, handler) == p)
                }
                sample(pass, "echo", count * 10) { check(bench.echoScalar(it.toLong(), ::fail) == it.toLong()) }
                sample(pass, "shared", count * 10) { check(bench.ownedValue(owner, ::fail) == 42L) }
            }
        }
    }
    println("OK")
}

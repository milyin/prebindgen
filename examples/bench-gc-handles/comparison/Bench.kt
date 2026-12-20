import bench.*
import kotlin.system.measureNanoTime

private val onError = JniErrorHandler<Nothing> { error(it ?: "native error") }

private fun checkOwners() {
    val plain = Token.tokenNew(-4294967297L, onError)
    val managed = TokenGc.tokenGcNew(4294967297L, onError)
    var errors = 0
    val stale = JniErrorHandler<Long> {
        check(!it.isNullOrEmpty())
        errors++
        -1L
    }
    repeat(2) {
        check(plain.tokenValue(onError) == -4294967297L)
        check(managed.tokenGcValue(onError) == 4294967297L)
    }
    repeat(2) { i ->
        plain.close()
        System.err.println("plain closed $i")
        check(plain.tokenValue(stale) == -1L)
        check(managed.tokenGcValue(onError) == 4294967297L)
    }
    repeat(2) { i ->
        managed.close()
        System.err.println("managed closed $i")
        check(managed.tokenGcValue(stale) == -1L)
    }
    check(errors == 4)
    println("CHECK OK")
}

fun main(args: Array<String>) {
    if (args.singleOrNull() == "check") return checkOwners()
    val (warmups, batches, reads, closes) = args.map(String::toInt)
    val plain = Token.tokenNew(7L, onError)
    val managed = TokenGc.tokenGcNew(7L, onError)
    try {
        for (pass in -warmups until batches) {
            for (case in 0..3) {
                val index = if (pass % 2 == 0) case else 3 - case
                var sink = 0L
                val elapsed = when (index) {
                    0 -> measureNanoTime {
                        repeat(reads) { sink += plain.tokenValue(onError) }
                    }
                    1 -> measureNanoTime {
                        repeat(reads) { sink += managed.tokenGcValue(onError) }
                    }
                    2 -> measureNanoTime {
                        repeat(closes) {
                            Token.tokenNew(1L, onError).close()
                            sink++
                        }
                    }
                    else -> measureNanoTime {
                        repeat(closes) {
                            TokenGc.tokenGcNew(1L, onError).close()
                            sink++
                        }
                    }
                }
                check(sink == if (index < 2) 7L * reads else closes.toLong())
                if (pass >= 0) println("$pass,$index,${if (index < 2) reads else closes},$sink,$elapsed")
            }
        }
    } finally {
        plain.close()
        managed.close()
    }
}

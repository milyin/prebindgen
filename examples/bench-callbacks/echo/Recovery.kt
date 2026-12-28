import bench.*

// A separate checked client. No timing and no changes to the benchmark jar.
private fun fail(message: String?): Nothing = error(message ?: "native error")

fun main() {
    var delivered = 0L
    val handler = scalarHandlerNew({ value ->
        check(echoScalar(value, ::fail) == delivered++)
    }, ::fail)
    try {
        scalarFire(handler, 32, ::fail)
        check(delivered == 32L)
    } finally {
        handler.close()
    }

    val sentinel = IllegalStateException("handler")
    val failure = runCatching {
        scalarFire(handler, 1) {
            check(echoScalar(Long.MIN_VALUE, ::fail) == Long.MIN_VALUE)
            throw sentinel
        }
    }
    check(failure.exceptionOrNull() === sentinel)
    check(scalarFire(handler, 1) { -1L } == -1L)
    check(echoScalar(Long.MAX_VALUE, ::fail) == Long.MAX_VALUE)
    println("RECOVERY OK")
}

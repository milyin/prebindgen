package bench
private val failure = OutOfMemoryError("constructor")
internal fun reject(raw: Long): Long {
    check(raw != 0L)
    throw failure
}
fun main() {
    check(runCatching { Token.tokenNew(-41L) }.exceptionOrNull() === failure)
    System.err.println("plain caught")
    check(runCatching { TokenGc.tokenGcNew(42L) }.exceptionOrNull() === failure)
    System.err.println("managed caught")
    for (raw in listOf(0L, 1L, 2L)) {
        val error = runCatching { JNINative.drop_Token_79107113c885de73(raw) }.exceptionOrNull()
        check(error is IllegalArgumentException && error.message == "null or misaligned allocation pointer")
    }
    println("rollback and invalid drop PASS")
}

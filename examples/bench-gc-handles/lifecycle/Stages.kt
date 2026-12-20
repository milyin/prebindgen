// Diagnostic for the external comparison's two develop-ABI builds only.
// Keep the benchmark caller, timing artifacts and official samples untouched.
package bench

import java.lang.management.ManagementFactory

private val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
private val thread = Thread.currentThread().id
private val onError = JniErrorHandler<Nothing> { error(it ?: "binding failure") }
private const val count = 50000
private val pointers = LongArray(count)
private val plain = arrayOfNulls<Token>(count)
private val managed = arrayOfNulls<TokenGc>(count)

private inline fun stage(pass: Int, name: String, body: (Int) -> Unit) {
    val bytes = bean.getThreadAllocatedBytes(thread)
    val start = System.nanoTime()
    repeat(count, body)
    val ns = System.nanoTime() - start
    val allocated = bean.getThreadAllocatedBytes(thread) - bytes
    if (pass >= 0) println("$pass,$name,$count,$ns,$allocated")
}

fun main() {
    check(bean.isThreadAllocatedMemorySupported)
    bean.isThreadAllocatedMemoryEnabled = true
    for (pass in -10..8) {
        stage(pass, "entry") { i ->
            val capture = Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
            try {
                pointers[i] = JNINative.call_token_new_e6785f51884f20f2(1L, capture)
                check(capture.status != 2 && pointers[i] != 0L)
            } finally { capture.release() }
        }
        stage(pass, "drop") { i -> JNINative.drop_Token_79107113c885de73(pointers[i]) }
        stage(pass, "plain-create") { i -> plain[i] = Token.tokenNew(1L, onError) }
        stage(pass, "plain-close") { i -> plain[i]!!.close() }
        stage(pass, "managed-create") { i -> managed[i] = TokenGc.tokenGcNew(1L, onError) }
        stage(pass, "managed-close") { i -> managed[i]!!.close() }
        stage(pass, "plain-pair") { Token.tokenNew(1L, onError).close() }
        stage(pass, "managed-pair") { TokenGc.tokenGcNew(1L, onError).close() }
    }
}

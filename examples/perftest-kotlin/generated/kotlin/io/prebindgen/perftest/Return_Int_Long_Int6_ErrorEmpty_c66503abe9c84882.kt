package io.prebindgen.perftest

internal class Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: Int = 0
    var s1: Long = 0L
    var s2: Int = 0
    var s3: Double = 0.0
    var s4: Boolean = false
    var s5: String? = null
    fun success0(v0: Int, v1: Long, v2: Int, v3: Double, v4: Boolean, v5: String?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s5 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882>()
        var depth = 0
        fun acquire(): Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882 {
            val index = depth
            if (index == frames.size) frames.add(Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_Int_Long_Int6_ErrorEmpty_c66503abe9c84882 = local.get().acquire()
    }
}

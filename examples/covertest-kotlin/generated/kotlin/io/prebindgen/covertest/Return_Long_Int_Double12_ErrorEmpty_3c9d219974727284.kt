package io.prebindgen.covertest

internal class Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: Long = 0L
    var s1: Int = 0
    var s2: Double = 0.0
    var s3: Boolean = false
    var s4: Int = 0
    var s5: Long = 0L
    var s6: Int = 0
    var s7: Double = 0.0
    var s8: Boolean = false
    var s9: Int = 0
    var s10: Long = 0L
    var s11: Int = 0
    fun success0(v0: Long, v1: Int, v2: Double, v3: Boolean, v4: Int, v5: Long, v6: Int, v7: Double, v8: Boolean, v9: Int, v10: Long, v11: Int) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; this.s7 = v7; this.s8 = v8; this.s9 = v9; this.s10 = v10; this.s11 = v11; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284>()
        var depth = 0
        fun acquire(): Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284 {
            val index = depth
            if (index == frames.size) frames.add(Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_Long_Int_Double12_ErrorEmpty_3c9d219974727284 = local.get().acquire()
    }
}

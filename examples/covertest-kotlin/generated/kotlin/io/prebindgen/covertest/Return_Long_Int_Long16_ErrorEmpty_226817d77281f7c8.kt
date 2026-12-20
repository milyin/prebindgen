package io.prebindgen.covertest

internal class Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: Long = 0L
    var s1: Int = 0
    var s2: Long = 0L
    var s3: Long = 0L
    var s4: Long = 0L
    var s5: String? = null
    var s6: Int = 0
    var s7: Long = 0L
    var s8: Int = 0
    var s9: Long = 0L
    var s10: Long = 0L
    var s11: Long = 0L
    var s12: String? = null
    var s13: Int = 0
    var s14: Long = 0L
    var s15: String? = null
    fun success0(v0: Long, v1: Int, v2: Long, v3: Long, v4: Long, v5: String?, v6: Int, v7: Long, v8: Int, v9: Long, v10: Long, v11: Long, v12: String?, v13: Int, v14: Long, v15: String?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; this.s7 = v7; this.s8 = v8; this.s9 = v9; this.s10 = v10; this.s11 = v11; this.s12 = v12; this.s13 = v13; this.s14 = v14; this.s15 = v15; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s5 = null
        s12 = null
        s15 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8>()
        var depth = 0
        fun acquire(): Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8 {
            val index = depth
            if (index == frames.size) frames.add(Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_Long_Int_Long16_ErrorEmpty_226817d77281f7c8 = local.get().acquire()
    }
}

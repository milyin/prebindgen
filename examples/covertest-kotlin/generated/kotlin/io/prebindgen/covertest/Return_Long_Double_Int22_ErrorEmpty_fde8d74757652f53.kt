package io.prebindgen.covertest

internal class Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: Long = 0L
    var s1: Double = 0.0
    var s2: Int = 0
    var s3: Long = 0L
    var s4: Long = 0L
    var s5: Long = 0L
    var s6: Long = 0L
    var s7: Int = 0
    var s8: Long = 0L
    var s9: String? = null
    var s10: String? = null
    var s11: Long = 0L
    var s12: Double = 0.0
    var s13: Int = 0
    var s14: Long = 0L
    var s15: Long = 0L
    var s16: Long = 0L
    var s17: Long = 0L
    var s18: Int = 0
    var s19: Long = 0L
    var s20: String? = null
    var s21: String? = null
    fun success0(v0: Long, v1: Double, v2: Int, v3: Long, v4: Long, v5: Long, v6: Long, v7: Int, v8: Long, v9: String?, v10: String?, v11: Long, v12: Double, v13: Int, v14: Long, v15: Long, v16: Long, v17: Long, v18: Int, v19: Long, v20: String?, v21: String?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; this.s7 = v7; this.s8 = v8; this.s9 = v9; this.s10 = v10; this.s11 = v11; this.s12 = v12; this.s13 = v13; this.s14 = v14; this.s15 = v15; this.s16 = v16; this.s17 = v17; this.s18 = v18; this.s19 = v19; this.s20 = v20; this.s21 = v21; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s9 = null
        s10 = null
        s20 = null
        s21 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53>()
        var depth = 0
        fun acquire(): Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53 {
            val index = depth
            if (index == frames.size) frames.add(Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_Long_Double_Int22_ErrorEmpty_fde8d74757652f53 = local.get().acquire()
    }
}

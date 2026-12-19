package io.prebindgen.covertest

internal class Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: String? = null
    var s1: Long = 0L
    var s2: Long = 0L
    var s3: ByteArray? = null
    var s4: Array<Any?>? = null
    var s5: Int = 0
    var s6: Int = 0
    var s7: Long = 0L
    var s8: Long = 0L
    var s9: Int = 0
    var s10: Long = 0L
    var s11: Boolean = false
    var s12: Int = 0
    var s13: ByteArray? = null
    var s14: ByteArray? = null
    fun success0(v0: String?, v1: Long, v2: Long, v3: ByteArray?, v4: Array<Any?>?, v5: Int, v6: Int, v7: Long, v8: Long, v9: Int, v10: Long, v11: Boolean, v12: Int, v13: ByteArray?, v14: ByteArray?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; this.s7 = v7; this.s8 = v8; this.s9 = v9; this.s10 = v10; this.s11 = v11; this.s12 = v12; this.s13 = v13; this.s14 = v14; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s0 = null
        s3 = null
        s4 = null
        s13 = null
        s14 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc>()
        var depth = 0
        fun acquire(): Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc {
            val index = depth
            if (index == frames.size) frames.add(Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_String_Long_Long15_ErrorEmpty_1d1700d03a11f4cc = local.get().acquire()
    }
}

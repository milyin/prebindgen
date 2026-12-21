package io.prebindgen.covertest

internal class Return_ByteArray_ShortArray_IntArray7_ErrorEmpty_6892a05dfd9d230a private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: ByteArray? = null
    var s1: ShortArray? = null
    var s2: IntArray? = null
    var s3: LongArray? = null
    var s4: DoubleArray? = null
    var s5: BooleanArray? = null
    var s6: LongArray? = null
    fun success0(v0: ByteArray?, v1: ShortArray?, v2: IntArray?, v3: LongArray?, v4: DoubleArray?, v5: BooleanArray?, v6: LongArray?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s0 = null
        s1 = null
        s2 = null
        s3 = null
        s4 = null
        s5 = null
        s6 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_ByteArray_ShortArray_IntArray7_ErrorEmpty_6892a05dfd9d230a>()
        var depth = 0
        fun acquire(): Return_ByteArray_ShortArray_IntArray7_ErrorEmpty_6892a05dfd9d230a {
            val index = depth
            if (index == frames.size) frames.add(Return_ByteArray_ShortArray_IntArray7_ErrorEmpty_6892a05dfd9d230a(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_ByteArray_ShortArray_IntArray7_ErrorEmpty_6892a05dfd9d230a = local.get().acquire()
    }
}

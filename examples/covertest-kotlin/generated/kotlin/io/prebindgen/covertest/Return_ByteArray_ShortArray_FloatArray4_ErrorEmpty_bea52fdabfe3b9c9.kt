package io.prebindgen.covertest

internal class Return_ByteArray_ShortArray_FloatArray4_ErrorEmpty_bea52fdabfe3b9c9 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: ByteArray? = null
    var s1: ShortArray? = null
    var s2: FloatArray? = null
    var s3: Array<Any?>? = null
    fun success0(v0: ByteArray?, v1: ShortArray?, v2: FloatArray?, v3: Array<Any?>?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s0 = null
        s1 = null
        s2 = null
        s3 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_ByteArray_ShortArray_FloatArray4_ErrorEmpty_bea52fdabfe3b9c9>()
        var depth = 0
        fun acquire(): Return_ByteArray_ShortArray_FloatArray4_ErrorEmpty_bea52fdabfe3b9c9 {
            val index = depth
            if (index == frames.size) frames.add(Return_ByteArray_ShortArray_FloatArray4_ErrorEmpty_bea52fdabfe3b9c9(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_ByteArray_ShortArray_FloatArray4_ErrorEmpty_bea52fdabfe3b9c9 = local.get().acquire()
    }
}

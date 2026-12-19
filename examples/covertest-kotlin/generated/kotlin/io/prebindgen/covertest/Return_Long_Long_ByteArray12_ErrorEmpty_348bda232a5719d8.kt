package io.prebindgen.covertest

internal class Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8 private constructor(private val pool: Pool) {
    var status: Int = 0
    var message: String? = null
    var discardSuccess: Boolean = false
    var s0: Long = 0L
    var s1: Long = 0L
    var s2: ByteArray? = null
    var s3: Array<Any?>? = null
    var s4: Long = 0L
    var s5: Long = 0L
    var s6: ByteArray? = null
    var s7: Array<Any?>? = null
    var s8: Long = 0L
    var s9: Long = 0L
    var s10: ByteArray? = null
    var s11: Array<Any?>? = null
    fun success0(v0: Long, v1: Long, v2: ByteArray?, v3: Array<Any?>?, v4: Long, v5: Long, v6: ByteArray?, v7: Array<Any?>?, v8: Long, v9: Long, v10: ByteArray?, v11: Array<Any?>?) { this.s0 = v0; this.s1 = v1; this.s2 = v2; this.s3 = v3; this.s4 = v4; this.s5 = v5; this.s6 = v6; this.s7 = v7; this.s8 = v8; this.s9 = v9; this.s10 = v10; this.s11 = v11; status = 1 }
    fun domainError0() { status = 3 }
    fun bindingError(message: String?, committed: Boolean) { this.message = message; discardSuccess = committed; status = 2 }
    fun release() {
        s2 = null
        s3 = null
        s6 = null
        s7 = null
        s10 = null
        s11 = null
        status = 0; message = null; discardSuccess = false
        pool.depth--
    }
    private class Pool {
        val frames = java.util.ArrayList<Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8>()
        var depth = 0
        fun acquire(): Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8 {
            val index = depth
            if (index == frames.size) frames.add(Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8(this))
            depth = index + 1
            return frames[index]
        }
    }
    companion object {
        private val local = ThreadLocal.withInitial { Pool() }
        fun acquire(): Return_Long_Long_ByteArray12_ErrorEmpty_348bda232a5719d8 = local.get().acquire()
    }
}

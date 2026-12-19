package io.prebindgen.perftest

public class PayloadVecHandler internal constructor(raw: Long) : io.prebindgen.perftest.NativeHandle(raw) {
    override val handleType: Long get() = -8606386385155913546L
    public fun take(): PayloadVecHandler = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = PayloadVecHandler(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.perftest.JNINative.drop_PayloadVecHandler_f1e2cc74851fd7f9(raw) }
}

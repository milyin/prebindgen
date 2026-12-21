package io.prebindgen.perftest.labelled

public class LabelledPayloadVecHandler internal constructor(raw: Long) : io.prebindgen.perftest.NativeHandle(raw) {
    override val handleType: Long get() = 7391307800226023802L
    public fun take(): LabelledPayloadVecHandler = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = LabelledPayloadVecHandler(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.perftest.JNINative.drop_LabelledPayloadVecHandler_68a8fdbbd22d5995(raw) }
}

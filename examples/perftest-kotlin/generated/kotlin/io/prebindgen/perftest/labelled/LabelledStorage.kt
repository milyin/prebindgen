package io.prebindgen.perftest.labelled

public class LabelledStorage internal constructor(raw: Long) : io.prebindgen.perftest.NativeHandle(raw) {
    override val handleType: Long get() = -3338250816146141728L
    public fun take(): LabelledStorage = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = LabelledStorage(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.perftest.JNINative.drop_LabelledStorage_3ad31ad267509dc5(raw) }
}

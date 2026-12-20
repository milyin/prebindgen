package io.prebindgen.perftest.labelled

public class LabelledPayloadHandler internal constructor(raw: Long) : io.prebindgen.perftest.NativeHandle(raw) {
    override val handleType: Long get() = -4915585549764301553L
    public fun take(): LabelledPayloadHandler = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = LabelledPayloadHandler(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.perftest.JNINative.drop_LabelledPayloadHandler_e8dc1950fce1ddc1(raw) }
}

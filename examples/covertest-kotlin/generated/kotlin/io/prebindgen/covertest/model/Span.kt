package io.prebindgen.covertest.model

public class Span internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = -5486992784393841898L
    public fun take(): Span = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = Span(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_Span_87a5a7459b1c5dcb(raw) }
}

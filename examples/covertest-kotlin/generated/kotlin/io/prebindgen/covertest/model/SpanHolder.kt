package io.prebindgen.covertest.model

public class SpanHolder internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = 3092778006384870043L
    public fun take(): SpanHolder = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = SpanHolder(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_SpanHolder_13e110354295c319(raw) }
}

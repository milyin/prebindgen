package io.prebindgen.covertest.resources

public class ZBytes internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = 8845423027215544201L
    public fun take(): ZBytes = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = ZBytes(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_ZBytes_fb677315dde62b4e(raw) }
}

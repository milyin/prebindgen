package io.prebindgen.covertest

public class StorageHandler internal constructor(raw: Long) : io.prebindgen.covertest.NativeHandle(raw) {
    override val handleType: Long get() = -3233873088822257214L
    public fun take(): StorageHandler = synchronized(this) { check(!isClosed) { "closed or consumed handle" }; val owner = StorageHandler(raw); markConsumed(); owner }
    override fun freeNative(raw: Long) { io.prebindgen.covertest.JNINative.drop_StorageHandler_56184e251ff1c31c(raw) }
}

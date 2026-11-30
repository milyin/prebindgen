package io.prebindgen.covertest

import io.prebindgen.covertest.JNINative.SequenceRow_Long_String_Long_3_b4558cb7b740d7c6 as WireRow
import io.prebindgen.covertest.callbacks.CallbackRow
import io.prebindgen.covertest.callbacks.callbackJobJoin
import io.prebindgen.covertest.callbacks.callbackRowResourceLive
import io.prebindgen.covertest.typedrows.typedRowsWorker
import java.util.concurrent.ConcurrentLinkedQueue

internal object IsolatedWorkerProbe {
    @JvmStatic external fun register(row: Class<*>)
    @JvmStatic external fun deliver(receiver: Any)
}

// The descriptor and c0 are valid. Registration fails at c1, after partial lookup.
@Suppress("UNUSED_PARAMETER")
private class MissingField(@JvmField val c0: Long, text: String?, last: Long)

private class Receiver {
    val deliveries = ConcurrentLinkedQueue<Pair<Thread, Any>>()

    fun run(row: Any) {
        deliveries.add(Thread.currentThread() to row)
        if (deliveries.size == 1) throw IllegalStateException("expected isolated worker callback failure")
    }
}

private fun requireIsolated(type: Class<*>, loader: ClassLoader) {
    check(type.classLoader === loader)
    try {
        Class.forName(type.name, false, ClassLoader.getSystemClassLoader())
        error("system loader can resolve ${type.name}")
    } catch (_: ClassNotFoundException) { }
}

fun checkIsolatedWorker(otherLoader: ClassLoader) {
    val loader = IsolatedWorkerProbe::class.java.classLoader
    val rowClass = WireRow::class.java
    requireIsolated(JNINative::class.java, loader)
    requireIsolated(rowClass, loader)
    requireIsolated(CallbackRow::class.java, loader)
    requireIsolated(Receiver::class.java, loader)
    NativeLibrary.ensureLoaded()

    // Exercise the generated cache before JNINative's initializer registers it.
    try {
        IsolatedWorkerProbe.register(MissingField::class.java)
        error("expected row registration to fail at the missing field")
    } catch (failure: NoSuchFieldError) {
        check(failure.message.orEmpty().contains("c1"))
    }
    IsolatedWorkerProbe.register(rowClass)
    IsolatedWorkerProbe.register(rowClass)

    val otherRow = Class.forName(rowClass.name, false, otherLoader)
    check(otherRow !== rowClass && otherRow.classLoader === otherLoader)
    try {
        IsolatedWorkerProbe.register(otherRow)
        error("expected registration to reject the second loader's class")
    } catch (failure: IllegalArgumentException) {
        check(failure.message == "output row type registered with a different class or schema")
    }

    val caller = Thread.currentThread()
    val receiver = Receiver()
    IsolatedWorkerProbe.deliver(receiver)
    val deliveries = receiver.deliveries.toList()
    check(deliveries.size == 2)
    val worker = deliveries.first().first
    check(worker !== caller && worker.isDaemon)
    deliveries.forEachIndexed { index, (thread, raw) ->
        check(thread === worker && raw.javaClass === rowClass)
        val row = raw as WireRow
        val number = 41L + index
        check(row.c0 == number && row.c1 == "héllo\u0000世界" && row.c2 == -number)
    }
    check(deliveries[0].second !== deliveries[1].second)
    println("isolated registration PASS: failed field lookup and retry, idempotence, second-loader rejection")
    println("isolated retained receiver PASS: two rows on one attached worker, cached metadata reused, exception cleared")

    // Exercise the public generated path using the same row cache. Its JVM
    // initializer registers the actual row classes, including the pinned row.
    val batches = ConcurrentLinkedQueue<List<Pair<Class<*>, String>>>()
    callbackJobJoin(typedRowsWorker({ rows ->
        try {
            check(Thread.currentThread() !== caller)
            batches.add(rows.map { it.javaClass to it.label })
        } finally {
            rows.forEach { it.first.close(); it.second.close() }
        }
    }))
    val expected = listOf(CallbackRow::class.java to "row0", CallbackRow::class.java to "row1")
    check(batches.size == 200 && batches.all { it == expected })
    check(callbackRowResourceLive() == 0L)
    println("isolated generated worker PASS: 200 callback batches, exact record classes and values")
}

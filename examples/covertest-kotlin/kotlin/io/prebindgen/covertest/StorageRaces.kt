package io.prebindgen.covertest

import io.prebindgen.covertest.storage.storageNew
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Phaser
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import java.util.concurrent.atomic.AtomicReferenceArray
import kotlin.concurrent.thread

// All three stores are empty. Only onError may produce the fallback.
private fun readEmpty(a: Storage, b: Storage, c: Storage): Long {
    val alreadyClosed = a.isClosed || b.isClosed || c.isClosed
    var rejected = false
    val length = storageTotalLen(a, b, c) { message ->
        check(!rejected && (a.isClosed || b.isClosed || c.isClosed))
        // Pin the two current diagnostics here to catch unrelated binding failures.
        check(message == "null or misaligned allocation pointer" || message == "closed or consumed handle") {
            "unexpected storageTotalLen failure: $message"
        }
        rejected = true
        -1L
    }
    check(!alreadyClosed || rejected) { "accepted a stale Storage" }
    check(length == if (rejected) -1L else 0L) { "unexpected storageTotalLen result: $length" }
    return length
}

private fun checkTransferredStorage() {
    storageNew().use { original ->
        storageNew().use { other ->
            check(readEmpty(original, other, other) == 0L)
            original.take().use { moved ->
                check(original.isClosed && !moved.isClosed)
                check(readEmpty(original, other, other) == -1L)
                // The wrappers share an address, even with the arguments reversed.
                check(readEmpty(original, other, moved) == -1L)
                check(readEmpty(moved, other, original) == -1L)
                check(readEmpty(moved, other, moved) == 0L)
            }
        }
    }
}

fun checkStorageRaces() {
    val pool = AtomicReferenceArray<Storage>(4)
    val readers = 4
    val writers = 2
    val rounds = 100
    val operationsPerRound = 30
    val phase = Phaser(readers + writers)
    val done = CountDownLatch(readers + writers)
    val failure = AtomicReference<Throwable?>()

    fun worker(name: String, action: () -> Unit) = thread(name = name, isDaemon = true) {
        try {
            action()
        } catch (e: Throwable) {
            failure.compareAndSet(null, e)
            phase.forceTermination()
        } finally {
            done.countDown()
        }
    }

    for (i in 0 until pool.length()) pool.set(i, storageNew())
    repeat(readers) { reader ->
        worker("storage reader $reader") {
            if (reader == 0) checkTransferredStorage()
            repeat(rounds) { round ->
                val slot = round % pool.length()
                val a = pool.get(slot)
                val b = pool.get((slot + 1) % pool.length())
                val c = pool.get((slot + 2) % pool.length())
                check(readEmpty(a, b, c) == 0L)
                if (phase.arriveAndAwaitAdvance() < 0) return@worker
                repeat(operationsPerRound) { i ->
                    val x = pool.get(i % pool.length())
                    val y = pool.get((i + 1) % pool.length())
                    val z = if (reader < 2) pool.get((i + 2) % pool.length()) else y
                    if (reader % 2 == 0) readEmpty(x, y, z) else readEmpty(z, y, x)
                }
                if (phase.arriveAndAwaitAdvance() < 0) return@worker
                // Both writers have retired every slot. No luck needed to see rejection.
                check(readEmpty(a, b, c) == -1L)
            }
        }
    }
    repeat(writers) { writer ->
        worker("storage writer $writer") {
            repeat(rounds) {
                if (phase.arriveAndAwaitAdvance() < 0) return@worker
                repeat(operationsPerRound) { i ->
                    val old = pool.getAndSet((i + writer) % pool.length(), storageNew())
                    when (i % 3) {
                        0 -> old.close()
                        1 -> old.take().close()
                        else -> { old.close(); old.close() }
                    }
                    check(old.isClosed)
                }
                if (phase.arriveAndAwaitAdvance() < 0) return@worker
            }
        }
    }
    // Never block the watchdog closing a monitor still held by a stuck worker.
    check(done.await(60, TimeUnit.SECONDS)) { "storage read or disposal deadlocked" }
    for (i in 0 until pool.length()) pool.get(i).close()
    failure.get()?.let { throw it }
}

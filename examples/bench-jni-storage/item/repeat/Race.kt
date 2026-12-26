import io.prebindgen.perftest.labelled.*
import java.util.concurrent.CountDownLatch
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit.SECONDS

fun main() {
    repeat(5) {
        val storage = storageNew()
        val rows = List(2048) { i ->
            LabelledPayload(i.toLong(), i, i.toDouble(), false, if (i % 2 == 0) null else "café $i")
        }
        storagePutSlice(storage, rows)
        val seen = mutableListOf<LabelledPayload>()
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        var resumed = false
        val handler = payloadHandlerNew({ row ->
            seen.add(row)
            if (seen.size == 1) {
                entered.countDown()
                resumed = release.await(20, SECONDS)
            }
        })
        val delivery = FutureTask { storageCallback(storage, handler) }
        Thread(delivery).start()
        check(entered.await(10, SECONDS))
        val close = listOf(FutureTask { handler.close() }, FutureTask { storage.close() })
        val threads = close.map { Thread(it).apply { start() } }
        try {
            val end = System.nanoTime() + SECONDS.toNanos(10)
            while (threads.any { it.state != Thread.State.BLOCKED }) {
                check(System.nanoTime() < end)
                Thread.sleep(1)
            }
            check(close.none { it.isDone })
        } finally {
            release.countDown()
        }
        delivery.get(10, SECONDS)
        close.forEach { it.get(10, SECONDS) }
        check(storage.isClosed && handler.isClosed && resumed)
        check(seen == rows)
    }
    println("Five concurrent closes passed")
}

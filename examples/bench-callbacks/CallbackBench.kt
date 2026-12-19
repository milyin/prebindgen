import bench.*
import kotlin.system.measureNanoTime

private var sink = 0L

private fun fail(message: String?): Nothing = error(message ?: "native error")

// Run only in the validation JVM. The bridge must close each value after delivery.
private fun checkOwnership() {
    val delivered = mutableListOf<Owned>()
    val handler = ownedHandlerNew({ owner ->
        check(ownedValue(owner, ::fail) == delivered.size.toLong())
        delivered.add(owner)
    }, ::fail)
    ownedFire(handler, 32, ::fail)
    handler.close()
    check(delivered.size == 32)
    for (owner in delivered) check(ownedValue(owner) { -1L } == -1L)
    check(ownedFire(handler, 1) { -1L } == -1L)
}

private fun callbacks(count: Long, warmup: Int, batches: Int) {
    val scalar = scalarHandlerNew({ x -> sink += x }, ::fail)
    val record = recordHandlerNew({ r -> sink += r.x + r.y }, ::fail)
    val owned = ownedHandlerNew({ _ -> sink++ }, ::fail)
    val cases = listOf(
        Triple("scalar", count * (count - 1) / 2, { scalarFire(scalar, count, ::fail) }),
        Triple("record", count * count, { recordFire(record, count, ::fail) }),
        Triple("owned", count, { ownedFire(owned, count, ::fail) }),
    )
    try {
        for (pass in -warmup until batches) {
            for ((name, expected, run) in if (pass < 0 || pass % 2 == 0) cases else cases.reversed()) {
                val before = sink
                val nanos = run()
                check(sink - before == expected) { "wrong total for $name" }
                if (pass >= 0) println("BENCH,$name,$count,$nanos")
            }
        }
    } finally {
        scalar.close()
        record.close()
        owned.close()
    }
}

private const val WIDTH = 16

private fun calls(count: Int, warmup: Int, batches: Int, directions: Boolean = false, only: String? = null) {
    require(count >= WIDTH && count % WIDTH == 0)
    val rows = List(WIDTH) { i -> Payload(1000L + i, i, i + 0.5, i % 2 == 0, null) }
    val labeled = rows.map { it.copy(label = "payload-${it.id}") }
    // Inputs live across iterations. Check and discard each returned value before the next call.
    val cases = if (directions) listOf(
        "batchInNull" to { measureNanoTime {
            repeat(count / WIDTH) { check(takeBatch(rows, ::fail) == WIDTH.toLong()) }
        } },
        "batchInString" to { measureNanoTime {
            repeat(count / WIDTH) { check(takeBatch(labeled, ::fail) == WIDTH.toLong()) }
        } },
        "batchOutNull" to { measureNanoTime {
            repeat(count / WIDTH) { check(makeBatch(false, ::fail) == rows) }
        } },
        "batchOutString" to { measureNanoTime {
            repeat(count / WIDTH) { check(makeBatch(true, ::fail) == labeled) }
        } },
    ) else listOf(
        "echo" to { measureNanoTime {
            repeat(count) { check(echoScalar(it.toLong(), ::fail) == it.toLong()) }
        } },
        "payloadNull" to { measureNanoTime {
            repeat(count) { check(echoPayload(rows[0], ::fail) == rows[0]) }
        } },
        "payloadString" to { measureNanoTime {
            repeat(count) { check(echoPayload(labeled[0], ::fail) == labeled[0]) }
        } },
        "batchNull" to { measureNanoTime {
            repeat(count / WIDTH) { check(echoBatch(rows, ::fail) == rows) }
        } },
        "batchString" to { measureNanoTime {
            repeat(count / WIDTH) { check(echoBatch(labeled, ::fail) == labeled) }
        } },
    )
    val selected = if (only == null) cases else listOf(cases.single { it.first == only })
    for (pass in -warmup until batches) {
        for ((name, run) in if (pass % 2 == 0) selected else selected.reversed()) {
            val n = if (name.startsWith("batch")) count / WIDTH else count
            val nanos = run()
            sink += n
            if (pass >= 0) println("BENCH,$name,$n,$nanos")
        }
    }
}

fun main(args: Array<String>) {
    if (args.first() == "check") {
        checkOwnership()
        callbacks(256, 1, 1)
        calls(256, 1, 1)
        calls(256, 1, 1, directions = true)
        println("CHECK OK")
        return
    }
    val warmup = args[1].toInt()
    val batches = args[2].toInt()
    if (args.getOrNull(3) == "directions") calls(args[0].toInt(), warmup, batches, directions = true, only = args.getOrNull(4))
    else if (args.getOrNull(3) == "calls") calls(args[0].toInt(), warmup, batches)
    else callbacks(args[0].toLong(), warmup, batches)
    println("SINK,$sink")
}

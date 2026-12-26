// Follow-up to the shared scalar result. Keep the owner local as in Controls.kt.
private fun fail(message: String?): Nothing = error(message ?: "native error")

fun main(args: Array<String>) {
    val checkOnly = args.single() == "check"
    val count = if (checkOnly) 20 else 160000
    bench.ownedNew(42L, ::fail).use { owner ->
        for (pass in -10 until (if (checkOnly) 0 else 9)) {
            val start = System.nanoTime()
            repeat(count) { check(bench.ownedValue(owner, ::fail) == 42L) }
            val elapsed = System.nanoTime() - start
            if (pass >= 0) println(elapsed)
        }
    }
    println("OK")
}

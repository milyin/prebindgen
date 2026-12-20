
fun main(args: Array<String>) {
    when (args[0]) {
        "flat" -> runPath(args, ::ObjectBoundary64) { largeFlatInputSum(it, onError) }
        "object" -> runPath(args, ::ObjectBoundary64Object) { largeObjectInputSum(it, onError) }
        else -> error("unknown path")
    }
}

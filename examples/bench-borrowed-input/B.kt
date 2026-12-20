
fun main(args: Array<String>) {
    require(args[0] == "flat")
    runPath(args, ::ObjectBoundary64) { largeFlatInputSum(it, onError) }
}

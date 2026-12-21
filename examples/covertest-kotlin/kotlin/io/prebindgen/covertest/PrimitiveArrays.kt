package io.prebindgen.covertest

import io.prebindgen.covertest.bulk.*

fun checkPrimitiveArrays() {
    val input = Arrays(
        byteArrayOf(1, 2, 3, 4),
        shortArrayOf(-1, 2),
        intArrayOf(3, -4, 5),
        longArrayOf(6, -7),
        doubleArrayOf(0.5, -1.25),
        booleanArrayOf(true, false, true),
        longArrayOf(-1L, 0L),
    )
    for (echo in listOf(::arraysEcho, ::arraysBulk)) {
        val fail = JniErrorHandler<Arrays> { error(it ?: "array binding failure") }
        val copy = echo(input, fail)
        check(copy == input && copy.hashCode() == input.hashCode())
        check(hashSetOf(input, copy).size == 1 && hashMapOf(input to 1)[copy] == 1)
        check(copy.bytes.contentEquals(byteArrayOf(1, 2, 3, 4)))
        check(copy.shorts.contentEquals(shortArrayOf(-1, 2)))
        check(copy.ints.contentEquals(intArrayOf(3, -4, 5)))
        check(copy.longs.contentEquals(longArrayOf(6, -7)))
        check(copy.doubles.contentEquals(doubleArrayOf(0.5, -1.25)))
        check(copy.flags.contentEquals(booleanArrayOf(true, false, true)))
        check(copy.raw.contentEquals(longArrayOf(-1L, 0L)))
        check(copy.toString().contains("flags=[true, false, true]"))
        check(copy.copy(ints = intArrayOf(3, -4, 6)) != input)
        check(copy.copy(flags = booleanArrayOf(true, true, true)) != input)
        copy.raw[0] = 0
        check(copy != input && input.raw[0] == -1L)
        for (size in listOf(2, 4)) {
            var rejected = false
            check(echo(input.copy(ints = IntArray(size)), JniErrorHandler {
                check(it == "wrong fixed array length")
                rejected = true
                input
            }) === input && rejected)
        }
        check(echo(input, fail) == input)
    }

    val edges = ArrayEdges(
        byteArrayOf(Byte.MIN_VALUE, -1),
        shortArrayOf(Short.MIN_VALUE, -1),
        floatArrayOf(Float.NaN, -0.0f),
        listOf(intArrayOf(Int.MIN_VALUE, -1)),
    )
    val copy = arrayEdgesEcho(edges)
    check(copy == edges && copy.hashCode() == edges.hashCode())
    check(copy.rows.single().contentEquals(intArrayOf(Int.MIN_VALUE, -1)))
    check(copy.copy(floats = floatArrayOf(Float.NaN, 0.0f)) != edges)
    check(copy.copy(rows = listOf(intArrayOf(0, -1))) != edges)
    check(copy.toString().contains("rows=[[-2147483648, -1]]"))
    val empty = edges.copy(floats = null, rows = emptyList())
    check(arrayEdgesEcho(empty) == empty)
    val ints = intArrayOf(Int.MIN_VALUE, 0, 7, Int.MAX_VALUE)
    check(fixedIntsEcho(intArrayOf(), JniErrorHandler {
        check(it == "wrong fixed array length")
        ints
    }) === ints)
    check(fixedIntsEcho(ints).contentEquals(ints))
    println("primitive arrays PASS")
}

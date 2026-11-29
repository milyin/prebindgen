package io.prebindgen.covertest

import io.prebindgen.covertest.members.model.Key
import io.prebindgen.covertest.members.model.Row
import io.prebindgen.covertest.members.model.asStr
import io.prebindgen.covertest.members.model.rowNew

internal fun checkMembers() {
    val key = Key.newKey("borrowed")
    key.use {
        check(key.asStr() == "borrowed")
        check(asStr(key) == "borrowed")
        key.append("!")
        check(key.asStr() == "borrowed!")
        check(key.consume() == 9UL)
        check(key.isClosed)
        check(key.asStr(onError = { "closed" }) == "closed")
    }

    val row = Row.fromText("41", byteArrayOf(1, 2))
    check(row.offset(1) == 42L)
    check(row.offset(-1) == 40L)
    check(row == rowNew(41L, byteArrayOf(1, 2)))
    println("Kotlin instance methods and companion factories passed")
}

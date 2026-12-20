package io.prebindgen.covertest

import io.prebindgen.covertest.collections.Payload
import io.prebindgen.covertest.collections.sliceIdSum
import io.prebindgen.covertest.enums.Priority
import io.prebindgen.covertest.model.boxedElemIdSum
import io.prebindgen.covertest.model.boxedOptPayloadId
import io.prebindgen.covertest.model.boxedOptPriorityWeight
import io.prebindgen.covertest.model.boxedPayloadId
import io.prebindgen.covertest.model.boxedRunIdSum
import io.prebindgen.covertest.model.wrappedFieldsSum

private fun checkFields(id: Long, boxed: Long?, plain: Long?, boxedEnum: Priority, plainEnum: Priority, expected: Long) {
    val fields = WrappedFields(id, boxed, plain, boxedEnum, plainEnum)
    // Read both pairs back through the same Kotlin types as their constructor inputs.
    val numbers: List<Long?> = listOf(fields.boxed, fields.plain)
    val priorities: List<Priority> = listOf(fields.boxed_enum, fields.plain_enum)
    check(numbers == listOf(boxed, plain) && priorities == listOf(boxedEnum, plainEnum))
    val sum = wrappedFieldsSum(fields)
    check(sum == expected) { "$fields expected $expected, got $sum" }
}

private fun checkBoxedLists(rows: List<Payload>, expected: Long) {
    val plain = sliceIdSum(rows)
    val elements = boxedElemIdSum(rows)
    val run = boxedRunIdSum(rows)
    check(plain == expected && elements == plain && run == plain) {
        "$rows expected $expected, got slice=$plain, boxed elements=$elements, boxed vector=$run"
    }
}

fun checkBoxedInputs() {
    checkFields(1L, 2L, 4L, Priority.Low, Priority.Low, 9L)
    checkFields(1L, null, 4L, Priority.Low, Priority.Low, 7L)
    checkFields(1L, 2L, null, Priority.Low, Priority.Low, 5L)
    checkFields(1L, null, null, Priority.Low, Priority.Low, 3L)
    checkFields(0L, null, null, Priority.High, Priority.Low, 11L)
    checkFields(0L, null, null, Priority.Low, Priority.High, 11L)

    val payload = Payload(7L, 1, 2.0, true)
    check(boxedPayloadId(payload) == 7L)
    check(boxedOptPayloadId(payload) == 7L)
    check(boxedOptPayloadId(null) == -1L)
    check(boxedOptPriorityWeight(Priority.High) == 10L)
    check(boxedOptPriorityWeight(null) == -1L)

    checkBoxedLists(listOf(Payload(1L, 0, 0.0, false), Payload(2L, 0, 0.0, false)), 3L)
    checkBoxedLists(emptyList(), 0L)
    println("Kotlin boxed fields, payloads, priorities and lists PASS")
}

package io.prebindgen.covertest

import io.prebindgen.covertest.enums.Priority
import io.prebindgen.covertest.model.Observation
import io.prebindgen.covertest.model.Reading
import io.prebindgen.covertest.model.observationNew
import io.prebindgen.covertest.model.observationWhich
import io.prebindgen.covertest.model.readingEach
import io.prebindgen.covertest.model.readingMaybe
import io.prebindgen.covertest.model.readingOf
import io.prebindgen.covertest.model.readingSeries

internal val expectedReadings = listOf(
    Reading.Missing,
    Reading.Exact(42L),
    Reading.Range(low = 1L, high = 9L),
    Reading.Labeled("warm", Priority.High),
    Reading.Companion(5L),
)

fun checkReadings() {
    check(readingMaybe(-1) == null)
    check(readingOf(0) === Reading.Missing)
    expectedReadings.forEachIndexed { which, expected ->
        check(readingOf(which) == expected)
        check(readingMaybe(which) == expected)

        val next = expectedReadings[(which + 1) % expectedReadings.size]
        for (fallback in listOf(null, next)) {
            val actual = observationNew(which, fallback != null)
            check(actual == Observation(7L, expected, fallback, "obs")) {
                "Expected reading $expected and fallback $fallback, got $actual"
            }
            check(observationWhich(actual) == which)
        }
    }

    check(observationWhich(Observation(1L, Reading.Range(2L, 3L), null, "n")) == 2)
    val labeled = Reading.Labeled("x", Priority.Low)
    check(observationWhich(Observation(1L, labeled, Reading.Missing, "n")) == 3)
    checkObservationTag()

    for (expected in listOf(emptyList<Reading>(), expectedReadings)) {
        check(readingSeries(expected.size) == expected)
        val seen = mutableListOf<Reading>()
        readingEach(expected.size, { seen.add(it) })
        check(seen == expected) { "Expected callbacks $expected, got $seen" }
    }
}

private fun checkObservationTag() {
    // The typed wrapper can only emit valid tags. Change just the required tag
    // on the native call, keeping a Labeled payload and a present Missing fallback.
    val native = JNINative::class.java.declaredMethods.single {
        it.name.startsWith("call_observation_which_")
    }
    fun invoke(tag: Int) = native.invokePacket(
        1L,
        tag, 0L, 0L, 0L, "x", Priority.Low.wireValue, 0L,
        0, 0L, 0L, 0L, null, 0, 0L,
        "n",
    )
    check(invoke(99).single() == "invalid enum tag")
    check(invoke(3).contentEquals(arrayOf(null, 3)))
}

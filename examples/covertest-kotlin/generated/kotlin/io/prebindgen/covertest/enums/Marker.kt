package io.prebindgen.covertest.enums

public sealed interface Marker {
public data object None_ : io.prebindgen.covertest.enums.Marker
public data class Ranked(
    public val v0: io.prebindgen.covertest.enums.Priority?
) : io.prebindgen.covertest.enums.Marker
}

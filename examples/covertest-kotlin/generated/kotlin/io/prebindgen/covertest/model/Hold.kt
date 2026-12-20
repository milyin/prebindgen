package io.prebindgen.covertest.model

public sealed interface Hold {
public data object Indefinite : io.prebindgen.covertest.model.Hold
public data class For(
    public val v0: kotlin.ULong
) : io.prebindgen.covertest.model.Hold
}

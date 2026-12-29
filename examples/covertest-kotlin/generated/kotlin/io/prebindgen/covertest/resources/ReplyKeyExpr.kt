package io.prebindgen.covertest.resources

public enum class ReplyKeyExpr(public val wireValue: kotlin.Int) {
    Any(0),
    MatchingQuery(1);

    public companion object Companion {
        public fun fromWire(`value`: kotlin.Int): ReplyKeyExpr = when (`value`) {
            0 -> Any
            1 -> MatchingQuery
            else -> throw kotlin.IllegalArgumentException("invalid enum discriminant: ${`value`}")
        }
    }
}

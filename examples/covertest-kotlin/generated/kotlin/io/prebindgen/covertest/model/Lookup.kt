package io.prebindgen.covertest.model

public interface LookupApi : AutoCloseable {
}

public sealed interface Lookup : LookupApi {
public data object Absent : io.prebindgen.covertest.model.Lookup { override fun close() {} }
public data class Found(
    public val v0: io.prebindgen.covertest.analytics.SummaryValue
) : io.prebindgen.covertest.model.Lookup
 { override fun close() { this.v0.close()
 } }
public data class Failed(
    public val v0: kotlin.String
) : io.prebindgen.covertest.model.Lookup
 { override fun close() {  } }
}

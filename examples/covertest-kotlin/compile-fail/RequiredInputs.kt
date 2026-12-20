package nullability.negative
import io.prebindgen.covertest.enums.CacheConfig
import io.prebindgen.covertest.enums.RepliesConfig
import io.prebindgen.covertest.nullability.*
fun requiredNulls() {
    CacheConfig(null, 0L) // REQUIRED_NULL
    RepliesConfig(null, 0L) // REQUIRED_NULL
    nullabilityHandleRead(null) // REQUIRED_NULL
    nullabilityText(null) // REQUIRED_NULL
    nullabilityBytes(null) // REQUIRED_NULL
    nullabilityWide(null) // REQUIRED_NULL
    nullabilityTextCallback(null) // REQUIRED_NULL
    nullabilityTextCallback({ null }) // REQUIRED_NULL
    nullabilityValues(null) // REQUIRED_NULL
    nullabilityValues(listOf(null)) // REQUIRED_NULL
    nullabilityValuesOptional(listOf(null)) // REQUIRED_NULL
    nullabilityHandlesOptional(listOf(null)) // REQUIRED_NULL
}

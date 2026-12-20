package io.prebindgen.covertest.analytics

import io.prebindgen.covertest.JniErrorHandler
import io.prebindgen.covertest.Storage

/** Widen an Int count to select the generated Long overload in this package. */
fun storageExpectSummary(
    s: Storage,
    count: Int,
    total: Double,
    onError: JniErrorHandler<Boolean>,
): Boolean = storageExpectSummary(s, count.toLong(), total, onError)

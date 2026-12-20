package contracts.negative

import io.prebindgen.covertest.Storage
import io.prebindgen.covertest.StorageApi
import io.prebindgen.covertest.analytics.SummaryValue
import io.prebindgen.covertest.collections.PayloadApi
import io.prebindgen.covertest.enums.PriorityKind
import io.prebindgen.covertest.members.model.RowApi

fun rejectUnconverted(api: StorageApi, storage: Storage, row: RowApi, payload: PayloadApi, rank: PriorityKind) {
    api.len(storage) // INVALID_CONTRACT
    val result: SummaryValue = api.summary() // INVALID_CONTRACT
    api.summary { count: Int, total: Double -> count + total } // INVALID_CONTRACT
    row.fromText("1", byteArrayOf()) // INVALID_CONTRACT
    val seq: Long = payload.seq // INVALID_CONTRACT
    val value: Long = rank.wireValue // INVALID_CONTRACT
}

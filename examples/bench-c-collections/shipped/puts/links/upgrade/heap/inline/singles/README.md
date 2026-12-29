# Reading and releasing one row on the slice writer builds

C callers upgrading from 0.5.1 need the cost of reading and releasing
a result, even if its label is null. For ID 55, replace
`storage_get(s, &p)` and `payload_drop(&p)` with
`labelled_storage_get(s, &p)` and `labelled_drop_payload(&p)`.
Both callers add the ID and drop every successful result.

**Measurement in progress.** The [tables](tables.md) retain every
completed attempt. The [method](method.md) includes replay and
build instructions. The full replay requires two quiet series per
length. Use `--progress` to verify an incomplete archive.

At 106 bytes the first quiet series took 8.28 ns on 0.5.1, 4.67 ns
on unchanged develop and 4.94 ns with the disposable writer hint.
The complete unlabelled loop took 43.73% and 42.61% less time on
develop than on 0.5.1. With the hint it took 39.34% and 39.79% less
time than on 0.5.1. The change from develop to the hint remains
unresolved at +6.23% and +5.25%, below 14.15% and 19.07% repeat noise.
The [earlier ID 7 conditional loss](../reads.md) stands separately.
The 119-byte comparison still needs its second quiet series.

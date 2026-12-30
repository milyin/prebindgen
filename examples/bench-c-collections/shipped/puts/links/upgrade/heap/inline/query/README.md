# Four C callers on the query workspace release

Maintainers checking the cost of a C upgrade could replay earlier
results, but Cargo rejected the old lock before building the current
library. Adding the single local package `query-c` restores the locked
offline build. The same 16 rows can now be checked with
`storage_put_slice(s, batch, n)` on 0.5.1 and
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
on the query merge, alongside the original ID and weighted callbacks.

**Timing pending.** The [independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
found slower unlabelled slice writes and weighted dispatch, while ID-only
dispatch improved. The [earlier heap series](../integrated/README.md)
went from 50.10 to 52.70 ns on its first 106-byte comparison.
None of the four new library digests occurs in the earlier benchmark
archive. All workload and label comparisons on these builds remain open.

## Verified builds

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).
B is [develop at the query merge](https://github.com/milyin/prebindgen/commit/fed9d6d34c25a93b1581d5a8b21a716eb149c508).
The lengths measure bytes in the absolute source directory name.
The [link tables](links.md) give the full library hashes and the
locations of the calls, entries, callbacks and Rust helpers.

| Source bytes | Rust writer A / B mod 64 | Rust dispatch A / B mod 64 | Checks |
|---:|---:|---:|---|
| 106 | 16 / 16 | 32 / 32 | [Links](results/106/links.json) · [Counts](results/106/checks.csv) |
| 119 | 32 / 32 | 48 / 48 | [Links](results/119/links.json) · [Counts](results/119/checks.csv) |

The two writers previously started at offsets 16 and 48 for the
106-byte build and 32 and 0 for 119. Both pairs now agree in offset.
All four 604-byte Rust writers have normalized SHA-256
`8ebfa0698febea77ad81d8643bcde371daea4d4b300ef69e6af9c3c7cf50957b`.
The C entries match their respective earlier normalized code. All
four 24-byte Rust dispatch bodies match byte for byte. The linked
subscribers retain the [original loops](../../../../../../batches/README.md).
Identical helper code alone cannot establish equal call time or
identify the cause of an earlier loss.

All four clients passed optimized and ASan/UBSan checks with leak
detection on each library. The generated benchmark bindings matched
both pins, including all six develop files. The separate 80 counter
rows cover two processes per case. Empty writes allocated nothing.
Unlabelled writes allocated one 640-byte block. Text required 33
allocations totalling 1,248 bytes on heap and 1,232 on control.
Dispatch allocated nothing. Frees balanced with no reallocation.

[Reproduction and protocol](method.md) cover the lock regression,
clean builds, actual library loads, checks, timing and replay.

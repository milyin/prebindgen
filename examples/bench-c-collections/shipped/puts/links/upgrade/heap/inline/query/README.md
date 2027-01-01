# Four C callers on the query workspace release

**C subscribers that update a weighted sum for each unlabelled row
still lose time on the query merge.** In the first quiet 106-byte series,
`storage_callback_vec(s, handler)` took 18.90 ns per 16-row batch on
0.5.1. With the same subscriber, `labelled_storage_callback_vec(s, handler)`
took 21.55 ns. The loss repeated at both source lengths. With text the
weighted subscriber got faster.

Adding just `query-c` to the benchmark lock let Cargo build the ordinary
release offline again. The same frozen libraries now serve both original
subscribers and both slice writers. None of their four library hashes
appears in the earlier benchmark archive.

## Paired results

The percentages are paired wall time changes in the first and second
quiet series. Positive means slower on the query merge. Each series
needs 14 of 16 agreeing signs and a median magnitude above its own
repeat p90. A direction needs both series to clear in that direction.

| Source bytes | Client | Null change | Null result | Text change | Text result |
|---:|---|---:|---|---:|---|
| 106 | Heap | +0.76 / +1.48% | Open | +0.11 / −0.33% | Open |
| 106 | Control | +0.83 / +0.39% | Open | −1.47 / +0.80% | Open |
| 106 | ID | −18.22 / −17.69% | Gain | −17.47 / −17.67% | Gain |
| 106 | Weighted | +14.05 / +14.43% | Loss | −11.37 / −11.44% | Gain |
| 119 | Heap | −2.18 / −2.55% | Open | −0.78 / −0.30% | Open |
| 119 | Control | −3.43 / −3.29% | Open | −0.58 / −0.37% | Open |
| 119 | ID | −4.08 / −4.38% | Open | −4.45 / −4.46% | Open |
| 119 | Weighted | +16.64 / +17.18% | Loss | −20.15 / −20.15% | Gain |

**Callbacks.** The [independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
found a 14.66% and 14.09% unlabelled weighted loss. Here the query
merge was slower in 32 of 32 rounds at 106 bytes and 31 of 32 at 119.
Both launch orders and thread time agree. Each callback still updates
the running sum per row. The ID-only gain from review repeated at 106
bytes. At 119 bytes its null and text changes stayed below repeat
variation, even with 16 faster rounds in the second text series.
The subscribers use different inputs and do different work, so their
difference cannot isolate a dispatch cost.

**Writes.** Review found a roughly 10% loss for the unlabelled control.
The [earlier heap comparison](../integrated/README.md) went from 50.10 to
52.70 ns at 106 bytes. Here `storage_put_slice(s, batch, n)` took 48.91 ns
and `labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
took 49.33 ns in the first quiet heap series. The two paired changes
fell below repeat p90 of 11.35% and 15.07%. At 119 bytes both unlabelled
writers were faster in 31 of 32 rounds, also within repeat variation.
Neither the earlier loss nor its recovery is established on these links.
Text writes remain open.

[All attempts](tables.md) show both orders, thread CPU, repeat variation,
activity and [decisions](tables.md#both-quiet-series). The [raw archive](results)
contains 2,688 timed launches in 21 attempts on CPU 3. Sibling CPU 7
was 1.10–5.18% busy in the 16 qualifying attempts. Four [heap](results/106/heap)
attempts and one [control](results/106/control) attempt at 106 bytes
exceeded the 10% limit (12.08–23.28%). Both labels were repeated in full.
No individual launches were trimmed.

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

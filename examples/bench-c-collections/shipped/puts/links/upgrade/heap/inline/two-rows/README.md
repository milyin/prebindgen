# Two rows per iteration in the weighted C subscriber

C subscribers that update a running sum still pay a cost when they upgrade
and the batch has no labels. The original weighted callback took 18.90 ns
on 0.5.1 and 21.55 ns on the query merge in the first quiet 106-byte
series. The trial processes two rows per iteration while preserving the
successive sums. For IDs 7 and 8 it produces 7, then 23, like the original.

Both subscribers passed the same prefix oracle at both source lengths
on both releases. It checked all prefixes on 21 deliveries per run,
including an empty batch, one row, an odd tail, 16 rows with and without
text and a mixed batch. The optimized and ASan/UBSan runs with leak
detection passed. The separate counter executable saw zero dispatch
allocations and one context drop per run.

The original subscribers are 105 bytes and advance by 40 bytes. Both
260-byte trial subscribers branch back to an 80-byte step. With no labels
they store the first sum before the second multiplication and addition.
These instruction offsets are relative to `batch` on both tested lengths.

| Trial ABI | Pair step | First store | Second store on null path | Back edge on null path |
|---|---:|---:|---:|---:|
| 0.5.1 | `+0x55` | `+0x86` | `+0xa0` | `+0xa8` |
| Query merge | `+0x55` | `+0x85` | `+0x9f` | `+0xa7` |

Both trials call the length accessor for each present label, including an
odd tail. The subscriber addresses matched within each release. The
exported entry and Rust dispatch addresses vary by source length. The
rebuilt libraries have different whole-file hashes from the query archive.
The control subscriber and normalized dispatch instructions matched the
archive. [Linked positions and library hashes](links.md)

## Timing checkpoint

Two of the sixteen required quiet series qualified. Both were at 106
source bytes. The unlabelled 0.5.1 subscriber went from 18.91 ns to
15.92 ns per batch (−15.95% paired). The unlabelled query subscriber
went from 21.97 ns to 12.84 ns (−41.02% paired). Each was faster in
16 of 16 rounds and cleared its own repeat p90. The text measurements
stayed within repeat variation. Both comparisons still need a second
quiet series. Neither upgrade pair nor either 119-byte build has a
qualifying series yet.

The [raw archive](results) and [attempt replay](attempts.md) retain
all four attempts and 512 timed launches. Two attempts were excluded
because the SMT sibling exceeded the activity limit. Reuse the prepared
binaries and resume at the next quiet series. [Reproduction and timing
commands](method.md)

The [unchanged upgrade result](../query/README.md) remains separate. It
found a repeatable unlabelled loss at both lengths and an improvement
with text. Recovery for callers using the original loop remains open.

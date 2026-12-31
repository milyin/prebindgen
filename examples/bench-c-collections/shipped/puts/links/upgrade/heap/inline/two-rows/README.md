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

The [unchanged upgrade result](../query/README.md) remains separate. It
found a repeatable unlabelled loss at both lengths and an improvement
with text. The new comparison currently contains build and correctness
evidence. The effects of the two-row loop and the existing unlabelled
upgrade loss remain open.

[Reproduction and timing commands](method.md)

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

## Paired timings

With null labels, both original subscribers improved when they used the
two-row loop. In the first 106-source-byte series, the query subscriber
went from 21.97 ns to 12.84 ns per batch. The query trial also beat the
original 0.5.1 caller at both source lengths with null labels and text.
The table gives paired wall-time changes in the two qualifying series.

| Source path bytes | Comparison | Null labels | Text labels |
|---:|---|---:|---:|
| 106 | 0.5.1 original → 0.5.1 trial | −15.95% / −15.80% | Open |
| 106 | Query original → query trial | −41.02% / −40.85% | Open |
| 106 | 0.5.1 trial → query trial | −19.35% / −19.34% | Open |
| 106 | 0.5.1 original → query trial | −32.55% / −32.50% | −16.60% / −16.41% |
| 119 | 0.5.1 original → 0.5.1 trial | −18.85% / −19.14% | Open |
| 119 | Query original → query trial | −40.65% / −41.11% | Open |
| 119 | 0.5.1 trial → query trial | Open | −22.64% / −22.80% |
| 119 | 0.5.1 original → query trial | −29.54% / −30.82% | −25.29% / −25.89% |

A result stays open unless both series agree in direction with at least
14 of 16 agreeing signs and a median magnitude above within-series
repeat p90. The [attempt replay](attempts.md) includes the individual
series, both launch orders, wall and thread times and host activity. The
[raw archive](results) retains 22 attempts and 2,816 timed launches,
including 6 attempts excluded for SMT sibling activity.
[Reproduction and timing commands](method.md)

The [unchanged upgrade result](../query/README.md) remains separate. It
found a repeatable unlabelled loss at both lengths and an improvement
with text. Recovery for callers using the original loop remains open.

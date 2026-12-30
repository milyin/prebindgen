# C batch reads, borrowed writes and output slots with the inline clone

C callers often read back 16 rows right after writing them. The
[trial that sped up unlabelled slice writes](../inline-c/README.md) also
changes how Rust copies those rows on a read. With full cleanup,
**unlabelled batch reads beat 0.5.1 at both build lengths**. Against
pinned develop the improvement repeated only at 106 bytes.

In the first quiet 106-byte series, calling
`storage_get_vec(s, &rows, &len)`, summing the IDs, dropping 16 rows
and freeing the block took 91.44 ns per batch on 0.5.1. With
`labelled_storage_get_vec(s, &batch)`, traversal through
`labelled_batch_view(&batch)` and one `labelled_drop_batch(&batch)`,
the same work took 61.78 ns on pinned develop and 48.02 ns with
the inline label-first clone. All three returned independent copies.

**The unlabelled borrowed write regressed against both baselines at
119 bytes.** In the first qualifying series, `storage_put_by_read(s, &p)`
took 10.65 ns on 0.5.1. With `labelled_storage_put_by_read(s, &p)` it
took 11.40 ns on pinned develop and 12.73 ns on the trial. The caller
retained the input in all cases. This benchmark leaves shipping code
unchanged.

Across [40 direct comparisons](tables.md#both-quiet-series), four
gains and two losses repeated. Both losses came from that same shared
write. The other 34 comparisons remain inconclusive, including every
text case. The 106 and 119 bytes describe the absolute name of the
source directory used to build Rust.

## Batch results

The percentages compare the trial directly with each baseline in
the first and second qualifying series. Negative is faster. A gain
or loss requires at least 14 of 16 agreeing signs and magnitude above
repeat p90 in both series. **Inconclusive does not establish parity.**

| Source bytes | Label | vs 0.5.1 | vs pinned develop |
|---:|---|---|---|
| 106 | Null | −47.90% / −47.93% gain | −21.64% / −22.35% gain |
| 106 | Text | −3.30% / −4.28% inconclusive | −2.50% / −3.08% inconclusive |
| 119 | Null | −35.07% / −35.33% gain | +4.11% / +1.39% inconclusive |
| 119 | Text | −2.29% / −1.73% inconclusive | −1.89% / +1.43% inconclusive |

At 119 bytes the unlabelled trial was slower than develop in 13
and 11 rounds. Both medians fell inside repeat variation of 33.24%
and 10.71%. The first qualifying series had 9.93% sibling activity,
just below the 10% cutoff. Text results remain unresolved against
both baselines at both lengths.

## Borrowed writes

The shared write replaces the stored row with an independent copy.
The updating write also increments the caller's sequence. At 119 bytes
the unlabelled shared write lost 31 of 32 rounds to each baseline.
Both order medians and thread CPU times agreed with the wall-time
losses in [series 6](archive/119/writes/6/samples.csv) and
[series 7](archive/119/writes/7/samples.csv).

| 119-byte shared write, null | First change | Repeat p90 | Second change | Repeat p90 |
|---|---:|---:|---:|---:|
| vs 0.5.1 | +19.36% | 4.79% | +19.82% | 10.03% |
| vs pinned develop | +11.19% | 5.07% | +11.51% | 7.51% |

The unlabelled update against develop cleared only the first series
at +7.94% against 7.75% repeat variation. The second had 13 slower
rounds and +5.54% against 19.11% variation. All updates, all text
writes and all 106-byte writes are inconclusive. At 106 bytes the
unlabelled shared write went the other way against 0.5.1, with
−14.24% and −15.11% changes inside 18.76% and 30.85% variation.
The change in direction across build lengths limits generalization.

## Output slots

Only **unlabelled live replacement at 119 bytes against pinned
develop** improved twice. The caller checks success and adds ID 55
before replacing the live row again. With `storage_get_into_init(s, &p)`
on 0.5.1 the first qualifying series measured 3.87 ns. With
`labelled_storage_get_into_init(s, &p)` it measured 4.33 ns on develop
and 3.74 ns on the trial. The trial beat develop in 31 of 32 rounds.
The first reduction narrowly exceeded 13.23% repeat variation.

| Unlabelled slot | vs 0.5.1 | vs pinned develop |
|---|---|---|
| 106 live | −14.94% / −15.64% inconclusive | −14.56% / −15.42% inconclusive |
| 106 vacant | −9.72% / −9.93% inconclusive | −12.62% / −9.64% inconclusive |
| 119 live | −3.40% / −3.80% inconclusive | −13.67% / −14.33% gain |
| 119 vacant | −7.76% / −6.94% inconclusive | −13.26% / −13.54% inconclusive |

At 106 bytes the second live reduction against 0.5.1 fell just below
15.72% repeat variation. At 119 bytes the second vacant reductions
against 0.5.1 and develop fell below 6.96% and 16.17% respectively.
No slot comparison showed a repeatable loss.

## What ran

The [106](archive/106/links.json) and [119](archive/119/links.json)
manifests record one set of three libraries per length. Each executable
checked which library it loaded. Labels were either absent or the 14
bytes of `hello, payload`.
The same modern client binaries ran on pinned develop and the trial.

In the [linked code](tables.md), the vector clone shrank from 499
to 440 bytes, the borrowed writer from 452 to 420, the live getter
from 295 to 290 and the vacant getter from 231 to 208. The 15-byte
modern update still calls the borrowed writer. The 0.5.1 update has
its own 481-byte body. Both modern listings at
[106](archive/106/trial.txt) and [119](archive/119/trial.txt) show
the trial calling the string clone directly without a separate row
clone. Function placement changes too. The timings cover the entire
caller and cannot isolate a particular instruction or the inline
attribute.

## Ownership and cleanup

The optimized and ASan/UBSan clients with leak detection passed on
all six builds. They summed IDs 0 through 15 to 120 and kept independent
results after destroying storage. The update stored sequence 73
before incrementing the caller to 74. Absence preserved a live row
and its original label and left the vacant slot untouched.

The [debugger](calls.gdb) observed 16 row drops followed by one block
release for each 0.5.1 batch, even without text. Both modern clients
visited the batch view and dropped the owner once. On a successful
vacant read the 0.5.1 client dropped a present string. The modern
client used the shipped helper, which dropped the whole record only
when a label was present. A live replacement releases the previous
label on success. Its final row remains live until teardown.

[Separate counts](method.md#clients-and-checks) give allocations and
requested bytes per call. Frees matched allocations. The optimized
clients observed zero reallocations.

| Caller | Null allocations / bytes | Text allocations / bytes |
|---|---:|---:|
| 0.5.1 batch | 2 / 1,280 | 34 / 1,888 |
| Both modern batches | 1 / 640 | 33 / 1,248 |
| Shared or updating write, all builds | 1 / 40 | 3 / 78 |
| Live or vacant read, all builds | 0 / 0 | 2 / 38 |

## Host activity and replay

On 29–30 December 2026 the [sampler](collect_batch.py) pinned
measurements to CPU 3 on an Intel Core i7-7700K. CPU 7 shares its core.
Of 37 complete series, 12 qualified and 25 were excluded at 10% or
higher sibling activity. Each pair below identifies the qualifying
series in chronological order. Each link includes CPU ticks, load
averages and hashes for all complete attempts in that group.

| Source bytes | Batch | Writes | Slots |
|---|---|---|---|
| 106 | [1, 2](archive/106/batch/provenance.json) | [1, 10](archive/106/writes/provenance.json) | [1, 3](archive/106/slots/provenance.json) |
| 119 | [10, 11](archive/119/batch/provenance.json) | [6, 7](archive/119/writes/provenance.json) | [3, 4](archive/119/slots/provenance.json) |

The [full tables](tables.md) link to 11,712 timing records and 732
counter records from complete series. A separate [interrupted
batch](method.md#interrupted-batch) retained 12 counts and no timing
rows. It was excluded and repeated in full. The [method](method.md)
gives the pins, commands, thresholds and replay tests. Even qualifying
series can include bursts of activity. The two 106-byte slot series
spanned different days, with the same binaries across both.

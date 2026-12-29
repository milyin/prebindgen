# Reading and releasing one row on the slice writer builds

C callers upgrading from 0.5.1 can read an unlabelled row and release
it in less time on both ordinary builds. For ID 55, replace
`storage_get(s, &p)` and `payload_drop(&p)` with
`labelled_storage_get(s, &p)` and `labelled_drop_payload(&p)`.
Both callers add the ID and drop every successful result. In the first
quiet 106-byte series that took 8.28 ns on 0.5.1, 4.67 ns on unchanged
develop and 4.94 ns with the disposable writer hint.

**Whether the hint slows the original cleanup loop remains
unresolved.** At 106 bytes, full reads without labels took longer
with the hint in 30 of 32 rounds against develop. The two median
increases of 6.23% and 5.25% were below repeat noise of 14.15% and
19.07%. The conditional ID 55 loop took longer with the hint in 29
of 32 rounds, with both increases below noise.

**The earlier conditional loss stands.** The [writer study](../reads.md)
used ID 7 and skipped the drop for null. At 106 bytes its first
quiet series went from 2.97 to 3.31 ns. The hint lost all 32 rounds,
with +10.81% and +11.29% above 7.58% and 5.10% noise. At 119 bytes
that comparison was unresolved. Those timings are separate from the
ID 55 measurements here. The shared writer stays unchanged.

## Paired results for ID 55

Each cell gives the two quiet series in percent. Positive means slower
on the right. **Bold** means both series cleared the
[paired rule](method.md#timing-and-interpretation). Every other cell
is unresolved. Each comparison uses direct pairs on the same host
and libraries within a length. The control skips the drop for null.

| Source bytes | Cleanup | Label | 0.5.1 → develop | 0.5.1 → hint | Develop → hint |
|---:|---|---|---:|---:|---:|
| 106 | Full | null | **-43.73 / -42.61** | **-39.34 / -39.79** | +6.23 / +5.25 |
| 106 | Full | text | -12.26 / -12.64 | -12.90 / -12.10 | +0.34 / +0.51 |
| 106 | Control | null | **-60.09 / -60.56** | **-55.70 / -54.63** | +11.92 / +13.07 |
| 106 | Control | text | -14.58 / -13.58 | -14.37 / -14.06 | -0.50 / -0.69 |
| 119 | Full | null | **-43.23 / -43.89** | **-41.12 / -40.71** | +5.02 / +5.35 |
| 119 | Full | text | -9.91 / -9.88 | -10.20 / -9.82 | +1.24 / +0.55 |
| 119 | Control | null | **-60.25 / -60.54** | **-54.38 / -55.25** | +14.74 / +13.96 |
| 119 | Control | text | -9.22 / -10.35 | **-11.47 / -10.37** | -1.95 / -0.17 |

**Neither modern build showed a repeatable loss against 0.5.1.** With
null labels, both beat legacy in all 32 quiet rounds at each length
under both cleanup policies. Full cleanup saved 42.61–43.89% on
develop and 39.34–41.12% with the hint. Skipping the drop increased
the apparent savings to 60.09–60.56% and 54.38–55.70% respectively.
The two loops have different branches and positions, so subtracting
their times would not isolate destructor cost.

**At 119 bytes the hint also tended to slow unlabelled reads against
develop.** Full cleanup lost 29 of 32 rounds. Both increases stayed
below repeat noise (5.25% and 11.83%). Conditional cleanup lost
30 of 32 rounds. Only its last series cleared, with +13.96% above
2.90% noise. The first +14.74% was below 19.14% noise. The ID 55
comparison therefore cannot establish a repeatable loss for either
cleanup policy at either length.

**With text, only one comparison cleared twice.** The 119-byte
conditional caller took 11.47% and 10.37% less time with the hint
than on 0.5.1. All full text comparisons remain unresolved, as do
all direct hint comparisons against develop. Both policies release
the text owner. The control still tests the label.

## Evidence

The [tables](tables.md) retain all 4,608 launches in 12 series on
CPU 3 of the same i7-7700K. Sibling CPU 7 stayed below 10% busy in
106-byte series 3 and 8 (6.62%, 6.72%) and 119-byte series 2 and 4
(4.77%, 0.70%). The other eight series are excluded in full. The
last series ran several hours later on the same frozen binaries.

The [build records and linked paths](method.md#linked-paths) show
the same null getter instructions as in the writer study for each
modern build, despite different whole-library hashes. Inlining the
writer changes getter code and placement together. This experiment
measures reads only and cannot establish write recovery or justify
shipping the hint.

Optimized, counter and ASan/UBSan clients with leak detection passed
on all six releases. The [checks](method.md#correctness-outside-timing)
cover absence, ID sums, independent results after storage destruction
and cleanup counts. Across 288 counter samples, null reads allocated
nothing. Text reads made two allocations totaling 38 bytes and freed
both. No reallocations occurred. See the [commands and replay](method.md)
for pins, checks and raw data.

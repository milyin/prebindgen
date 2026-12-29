# Moving panic cleanup out of C slice writes

C callers replacing 16 unlabelled rows still lack a demonstrated speedup
on the 106-byte build. Moving panic cleanup to a cold helper removed
four instructions from each successful call.
In the first quiet heap series, replacing 16 rows took 48.96 ns with
`storage_put_slice(s, batch, n)` on 0.5.1. With
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
it took 51.81 ns on develop and 53.06 ns in the trial. All three kept
the caller's array and stored an independent copy.

## Paired results

Positive means slower on the right. Each cell gives the two quiet
paired changes in percent for null labels. **Bold** means both series
cleared the [paired rule](method.md#prepare-and-sample). Length counts
bytes in the absolute source directory name.

| Length | Caller | 0.5.1 → develop | Develop → cold | 0.5.1 → cold |
|---:|---|---:|---:|---:|
| 106 | Heap | **+5.63 / +4.78** | +2.48 / +2.28 | +8.03 / +7.06 |
| 106 | Control | **+6.68 / +7.80** | +2.32 / +1.43 | **+9.33 / +9.29** |
| 119 | Heap | **−17.93 / −17.99** | +0.06 / +0.34 | −17.36 / −18.64 |
| 119 | Control | **−15.82 / −18.30** | −1.11 / +0.19 | **−17.42 / −18.35** |

**Both 106-byte losses reproduced on develop.** The cold helper left
the control slower than 0.5.1 in all 32 rounds. Both orders and
thread time agree. The heap trial was slower than 0.5.1 in 29 of 32 rounds,
but the second change of +7.06% fell below 17.73% repeat p90.
That comparison remains inconclusive. Neither caller improved
reliably over develop. The heap trial trailed develop in 30 of
32 rounds, but neither paired change exceeded repeat noise.

**At 119 bytes**, develop beat 0.5.1 for both unlabelled callers.
The trial also beat 0.5.1 twice on the control. On heap the trial
was faster in all 32 rounds, but the second change of −18.64%
fell inside 27.31% repeat noise. That result is inconclusive.

**No new loss or gain cleared against develop.** All text results
were inconclusive, including comparisons against 0.5.1. The
[two-series decisions](tables.md#both-quiet-series) distinguish a
single qualifying result from a repeatable direction. These data
cannot establish equal performance. They give no reason to adopt
the shared change. Adoption would also require checked JNI, callback,
read and transfer comparisons, which this write experiment omits.

The [archive](results) retains all 18 attempts, 3,456 timed launches
and 324 counter rows. On the shared i7-7700K, CPU 7 was 1.50–6.63%
busy during the eight qualifying series on CPU 3. Ten attempts
reached the 10% exclusion threshold (10.25–71.61%). No rounds were
removed within a series. Even quiet series can contain short bursts.
See [all attempts](tables.md) for sibling activity, wall and thread
time, order splits and repeat noise. [Reproduction](method.md)
includes exact source and lock pins, replay and fresh builds.

## What changed on a successful call

The [disposable edit](build_cold.py) leaves `boundary` inlined and
passes the caught payload to one cold helper. The helper builds
`"Rust operation panicked"`, drops the payload, then returns the string.
Ordinary errors and successful results still pass through. The
generated loan and `*s = payloads.to_vec()` stay unchanged.

| Release | Success instructions | Reserved bytes | Saved registers | Total stack bytes | Writer call offset | Entry bytes including failure |
|---|---:|---:|---|---:|---|---:|
| 0.5.1 | 11 | 40 | None | 40 | +0x1c | 196 |
| Develop | 14 | 48 | r15, r14, rbx | 72 | +0x18 | 315 |
| Cold | 10 | 48 | rbx | 56 | +0x14 | 163 |

Both lengths give the same counts, including the call and return.
Each entry makes one indirect call on success. The
[trial entry](results/106/cold.txt#L149) still saves rbx. It no
longer pushes or pops r15 and r14. The other successful instructions
match [develop](results/106/develop.txt#L149) after accounting for the
call displacement. The helper call at +0x34 follows `catch_unwind`
cleanup on the exception path. The smaller entry excludes the shared
helper and gives no measure of total library size or failure latency.

| Source bytes | Release | C entry | Rust writer | Writer mod 64 | Null clone / cleanup targets mod 64 |
|---:|---|---|---|---:|---|
| 106 | [0.5.1](results/106/legacy.txt) | 0x14550 | 0x14b10 | 16 | 0 / 48 |
| 106 | [Develop](results/106/develop.txt) | 0x74770 | 0x8a730 | 48 | 32 / 16 |
| 106 | [Cold](results/106/cold.txt) | 0x67750 | 0x7ccb0 | 48 | 32 / 16 |
| 119 | [0.5.1](results/119/legacy.txt) | 0x14560 | 0x14b20 | 32 | 16 / 0 |
| 119 | [Develop](results/119/develop.txt) | 0x747c0 | 0x8a780 | 0 | 48 / 32 |
| 119 | [Cold](results/119/cold.txt) | 0x677a0 | 0x7cd00 | 0 | 48 / 32 |

The 604-byte trial writer matches develop after normalizing linked
displacements and checking target symbols. Its two null branches
still target +0x70 and +0x1a0. The writer moves by −0xda80,
preserving both offsets modulo 64. The entry moves by −0xd020,
changing its offset by 32 modulo 64. Absolute addresses, stack depth,
return sites and other code change together. Whole-call timings
cannot isolate the cost of the removed saves and restores.
No placement was forced.

## Behavior and ownership

The [Rust probe](boundary.rs) passed on both modern trees. Success
returned 42, an ordinary error retained its text and original buffer,
and a panicking call dropped its local guard during unwind and its
payload once after the catch. The next call returned 43. All 19
runtime unit tests and the doctest passed on each tree.
The [isolated C fixture](abort.c) exercised an existing non-Result
source panic on each of the four modern libraries. Each reported
`non-Result source panic`, then `C binding failed: Rust operation panicked`,
then terminated with SIGABRT. The [106](results/106/links.json) and
[119](results/119/links.json) records tie the checks to library hashes.
The slice caller itself never supplied invalid inputs.

Both [callers](../../README.md#what-the-two-callers-measure) reuse a
16-row input. Heap uses 14-byte labels and restores the original first
replacement after calibration. Control embeds its array, uses 13-byte
labels and replaces like with like. Both include the independent
copy and old-owner cleanup. The calibration and timed heap loops and
control call matched the [integrated links](../integrated/README.md).
The two modern sides used identical caller binaries.

Optimized and ASan/UBSan C checks with leak detection against ordinary
release Rust exercised input reuse and release, independent ordered
snapshots, replacement, mixed labels, clearing and saved data after
storage destruction. Empty, null and text calls balanced 0, 1 and 33
allocations with matching frees and zero reallocations. The array
requested 640 bytes. Text raised the total to 1,248 bytes on heap and
1,232 on control. Counter processes ran outside timing.

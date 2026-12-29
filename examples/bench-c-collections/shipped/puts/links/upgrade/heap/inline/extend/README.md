# Extending a fresh vector with label-first copies

C callers who keep an array of 16 unlabelled rows saw writes rise
from about 48 ns to 53 ns in the [upgrade review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427).
Preallocating the vector saved 29 instructions over collecting the
same rows. The 106-byte control improved over unchanged develop,
but recovery against 0.5.1 remains unresolved. The 119-byte heap
caller slowed by 15.38% and 15.15% against develop.

In the second quiet 106-byte control series,
`storage_put_slice(s, batch, n)` took 48.47 ns on 0.5.1.
With `labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`,
develop took 51.92 ns and the trial took 39.39 ns. These are medians
over launches. The decision uses paired changes over rounds.

**Keep the shared writer unchanged.** The 106-byte control beat 0.5.1
in 16 and 15 rounds respectively. The first reduction of 19.62%
exceeded 13.18% repeat variation. The second reduction of 19.58%
fell below 33.70% repeat variation. Against develop, both reductions
cleared (25.92% and 23.80% against 8.81% and 21.26%).
[The task](https://github.com/milyin/prebindgen/issues/1248) requires
both comparisons to clear twice and no new repeatable loss.

## Results

Paired changes for the two quiet series of 16 unlabelled rows.
Positive means slower on the right. **Bold** means both series
cleared in the same direction. All other comparisons are unresolved.

| Source bytes | Caller | 0.5.1 → develop | 0.5.1 → extend | Develop → extend |
|---:|---|---:|---:|---:|
| 106 | Heap | +5.76 / +5.43% | **−22.21 / −17.81%** | **−26.11 / −22.10%** |
| 106 | Control | +6.95 / +6.54% | −19.62 / −19.58% | **−25.92 / −23.80%** |
| 119 | Heap | **−17.58 / −17.15%** | −5.31 / −5.22% | **+15.38 / +15.15%** |
| 119 | Control | **−18.06 / −16.23%** | −4.67 / −3.33% | +16.40 / +14.78% |

The 106-byte heap caller beat both baselines in all 32 unlabelled
rounds. At 119 bytes it lost to develop in all 32. The 119-byte
heap reductions against 0.5.1 cleared once. In series two the
5.22% reduction fell below 6.83% repeat variation despite 16
agreeing signs.

The 119-byte control also lost to develop in all 32 rounds. Only
the first increase cleared. The second increase of 14.78% fell below
15.49% repeat variation. Both comparisons for this caller against
0.5.1 and develop remain unresolved for extend.

No text comparison cleared twice. The original [upgrade loss](../README.md#results)
remains open. The write results rule out shipping, so there was no
new C read or JVM timing campaign.

The [tables](tables.md) report wall and thread times, both launch
orders, repeat variation, activity and counts. All comparisons use
the same frozen links. The later [JNI sample](https://github.com/milyin/prebindgen/pull/1247)
and [encoding](https://github.com/milyin/prebindgen/pull/1246) changes
are outside the measured pin. Neither changed the slice writer or
the C clients.

[Raw data](results) covers 1,536 launches and 144 counter rows.
All eight attempts qualified, with 1.51–9.27% sibling activity.
None were excluded. Short bursts remain possible.

## Where the 29 instructions went

[The disposable assignment](build_extend.py) reserves one fresh
vector and extends it with a map that clones the optional label before
copying the scalar fields. Only a completed vector replaces storage.
The caller keeps its array. Derived Clone, the direct slice loan,
panic handling, layout and allocator stay as on
[develop](https://github.com/milyin/prebindgen/commit/0752535cc3b7aa77285a70e9485dc65b69980c69).

The [second-write traces](tables.md) include all helper bodies and
all 16 old owners. Common allocator and string routines count as call
instructions. Both ordinary builds gave these counts.

| Unlabelled replacement | Develop | Label-first collect | Label-first extend |
|---|---:|---:|---:|
| Fixed instructions | 63 | 132 | 103 |
| Clone instructions per row | 26 | 17 | 17 |
| Drop instructions per old row | 6 | 6 | 6 |
| Total instructions | 575 | 500 | 471 |
| Stack accesses | 123 | 71 | 61 |
| Calls | 3 | 5 | 4 |
| Capacity checks / growths | 0 / 0 | 0 / 0 | 0 / 0 |

With [collect](results/106/first.txt), 135 instructions in the writer,
53 in `from_iter` and 312 in `fold` add up to 500. With
[extend](results/106/extend.txt), the writer allocates at +0x36
and calls `fold` directly at +0x8c. The writer now executes 159
instructions and the fold still executes 312. Removing the 53
instructions in `from_iter` added 24 in the writer. Fixed stack
accesses fell from 55 to 45. The remaining stack access per unlabelled
clone is the comparison with the saved loop bound at fold +0xab.

On the [119-byte build](results/119/extend.txt), the writer moved from
0x8bea0 with collect to 0x8b6a0 with extend and the fold moved from
0x8d790 to 0x8cf30. At both lengths the rebuilt develop and collect
writers and helpers match the [earlier study](../first/README.md)
at the same addresses. Only a cold panic reference at C entry +0xd2
differs in the decoded instructions. Work counts alone cannot isolate
the effect of code placement on timings.

Text replacements took 1,023, 900 and 871 instructions respectively.
Every text clone calls the shim, allocates a box and calls string
clone. Each old text row frees a string buffer and a box. All three
writers also call the shim once, allocate one fresh vector and free
the previous vector once. On extend the old row loop starts at +0xd8.
The old vector free at +0x10e precedes installation at +0x119 and
+0x121. Neither label-first loop has the per-row capacity check seen
in the [reserved push trial](../fresh/README.md).

## Ownership and cleanup

Optimized clients and separate ASan/UBSan clients with leak detection
ran against the release Rust libraries. The [heap caller](../../heap.c)
and [additional checks](../../../ownership.c) cover empty clearing,
mixed labels, reuse of the input, ordered independent snapshots after
input release, replacement and cleanup after storage destruction.
All six generated C and Rust files matched on the six modern builds.

Both callers balanced 0, 1 and 33 allocations and frees on empty,
unlabelled and text replacements, without reallocations. The
unlabelled vector took 640 bytes. Text raised the total to 1,248
bytes for heap and 1,232 for control. [Untimed checks](../first/check_clients.py)
also passed for both ID 55 cleanup policies, conditional ID 7, take,
the ID-only subscriber and the weighted subscriber.

[Build commands, counting rules and timing protocol](method.md)

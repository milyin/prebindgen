# The label-first clone slows single-row C reads

C callers pay more to retrieve an independent row with the
[clone that sped up slice writes](../README.md). In the first
106-byte series, reading ID 55 without a label and dropping it took
8.21 ns with `storage_get(s, &p)` and `payload_drop(&p)` on 0.5.1.
With `labelled_storage_get(s, &p)` and `labelled_drop_payload(&p)`
it took 4.59 ns on pinned develop and 11.66 ns in the trial. Skipping
the drop when the label was null still took 10.29 ns in the trial,
up from 3.00 ns on develop.

**Stop at single reads.** The increase cleared the
[paired rule](method.md#timing) twice. This is a new cost of the
trial. Develop already beats 0.5.1 on these unlabelled reads.
The [task](https://github.com/milyin/prebindgen/issues/1265) stops
the experiment here, before timing vector reads, borrowed writes,
slots, transfers or subscribers. Shared code stays unchanged.

## Paired changes

Bytes gives the length of the source directory name. Each cell gives
the two median wall changes in percent. Positive
means the right-hand build was slower. **Bold** means both quiet
series cleared in the same direction. Other cells remain open.
The separate ID 7 control uses the earlier caller with its own
input and running sum. Both conditional loops skip only a null
label's drop. Every caller releases a present label.

| Bytes | ID | Cleanup | Label | 0.5.1 → develop | 0.5.1 → trial | Develop → trial |
|---:|---:|---|---|---:|---:|---:|
| 106 | 55 | Full | null | **-43.89 / -43.69** | **+42.59 / +43.62** | **+154.34 / +154.73** |
| 106 | 55 | Full | text | -12.60 / -12.29 | +9.87 / +10.17 | **+25.85 / +26.08** |
| 106 | 55 | Conditional | null | **-61.11 / -60.59** | **+34.55 / +35.82** | **+243.60 / +245.02** |
| 106 | 55 | Conditional | text | **-13.29 / -13.45** | **+10.10 / +9.62** | **+27.05 / +26.57** |
| 106 | 7 | Conditional | null | **-59.97 / -60.51** | **+40.55 / +38.56** | **+252.16 / +250.85** |
| 106 | 7 | Conditional | text | **-12.57 / -12.28** | +10.77 / +11.41 | +26.59 / +26.83 |
| 119 | 55 | Full | null | **-43.31 / -41.78** | **+43.36 / +44.04** | **+154.78 / +153.54** |
| 119 | 55 | Full | text | **-9.95 / -9.44** | +11.44 / +12.14 | **+23.66 / +24.63** |
| 119 | 55 | Conditional | null | **-60.64 / -60.12** | **+35.23 / +35.94** | **+245.22 / +238.69** |
| 119 | 55 | Conditional | text | -10.39 / -9.64 | +11.72 / +11.86 | +24.77 / +23.81 |
| 119 | 7 | Conditional | null | **-60.45 / -60.32** | **+38.21 / +39.91** | **+252.44 / +252.33** |
| 119 | 7 | Conditional | text | -9.17 / -9.22 | +15.89 / +15.00 | **+27.40 / +26.34** |

For **ID 55 without a label**, every trial comparison lost all
32 rounds against each baseline. Relative to develop, full reads
took 153.54–154.78% longer and conditional reads took 238.69–245.22%
longer. Both launch orders and thread CPU times agreed. Skipping
the drop leaves the extra getter work in place.

For **ID 55 with text**, full reads lost to develop on both links
but remain unresolved against 0.5.1. At 106 bytes the first increase
over 0.5.1 was 9.87% against 15.35% repeat noise. At 119 bytes
the second was 12.14% against 12.79%. The conditional caller lost
to both baselines at 106 bytes. At 119 bytes it lost all 32 rounds
to develop, but the second increase of 23.81% fell below 29.86%
noise. None of the three conditional text comparisons at that
length cleared twice.

For **ID 7 without a label**, the first qualifying 106-byte series
went from 7.33 ns on 0.5.1 and 2.93 ns on develop to 10.31 ns in
the trial. The trial lost to each baseline at both lengths. For text only the
119-byte loss to develop repeated. The 106-byte trial increase of
26.59% against develop in its first quiet series was below 33.55%
repeat noise. The [earlier writer hint](../../reads.md) used a
different candidate. Its measurements stay separate.

The archive retains all 2,496 launches and 156 optimized counter
samples in nine attempts on CPU 3 of an i7-7700K. The first
106-byte ID 7 series was excluded in full because sibling CPU 7
was 13.07% busy. The other eight ranged from 0.63% to 5.73%.
The [initial short screen](https://github.com/milyin/prebindgen/issues/1265)
under load contributes no samples here.

## Where the extra work appears

The C API, the two getter hints, the five-field layout and the
generated panic boundary are unchanged. The trial replaces the
derived Clone with the [label-first implementation](../build_clone.py)
in a disposable tree. The Rust getter still calls `s.first().cloned()`.
The [slice writer](../README.md) never entered the standalone clone
on the measured writes. The single-row getter does.

| Source bytes | Develop getter | Trial getter | Trial call | Slot → row clone |
|---:|---|---|---|---|
| 106 | [0x73c40](results/106/develop-single-0.txt) | [0x73c70](results/106/trial-single-0.txt) | 0x73c8c | 0xd4078 → 0x8ded0 |
| 119 | [0x73c90](results/119/develop-single-0.txt) | [0x73cc0](results/119/trial-single-0.txt) | 0x73cdc | 0xd40c8 → 0x8df20 |

On both links develop branches past allocation for a null label.
The trial calls the clone at getter +0x1c for either kind of
present row. The null test moves inside that helper. The getter
shrinks from 510 to 416 bytes. Including the 187-byte helper gives
603 bytes. The helper is shared, so this sum describes the symbols
on the read path. It does not measure growth of the library.

For null, the getter goes from 33 executed instructions to 35 plus
27 in the clone. The ID 55 full loop grows from 58 to 87 including
the unchanged 13-instruction drop. The [conditional
loop](results/106/trial-conditional-0.txt) grows from 45 to 74
and [ID 7](results/106/trial-run-0.txt) from 44 to 73. Both skip
the drop. For [text](results/119/trial-single-1.txt) the getter
goes from 50 instructions to 35 plus 41. All three callers drop
the owner. Modern cleanup clears the five fields, tests the old
label, then releases the buffer and the 24-byte owner if present.
The [legacy wrapper](results/106/legacy-single-0.txt) forwards to
its Rust getter, which also skips allocation for null.

The [traces](tables.md) count calls to the string and allocator
routines without entering them. Code generation and placement vary
together. These measurements cannot isolate the time spent on a
call, a load, a store or an alignment change. They compare the pinned
builds used for the write study, rebuilt here from clean archives.
Later changes on the target branch are outside that comparison.

## Checks outside timing

Optimized clients and ASan/UBSan clients with leak detection passed
on all six releases. Missing rows contributed zero and required no
cleanup. Independent results survived storage destruction and the
release of other snapshots. Both optimized and sanitizer counters
found no allocation for null. A text read made two allocations and
freed both, totaling 38 bytes for ID 55 and 37 bytes for ID 7. The
optimized counters recorded no reallocations. The ID 55 counter
verified one drop per success except for conditional null.

See the [build and replay commands](method.md), [linked and paired
tables](tables.md) and raw records for [106](results/106) and
[119](results/119). The measured baseline is
[the write trial's develop pin](https://github.com/milyin/prebindgen/commit/e8eb363dbeeb89c628245961915b66d32c1f45b2).
All six rebuilt library hashes differ from the earlier write archive.
Each read comparison reuses its own frozen libraries. The two
experiments cannot be combined into an end-to-end speed estimate.

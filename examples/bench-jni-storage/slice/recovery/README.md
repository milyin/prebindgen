# Packed JNI slice input with bounded native buffers

**Both label cases beat 0.5.1 in the matched 16-row test.** With null
labels, `storagePutSlice` now takes about 225–226 ns against 241 ns.
The [original develop comparison](../README.md#storage-comparisons)
found a roughly 49-fold slowdown without text and a 3.3-fold slowdown
with text.

| Label | Series | 0.5.1 ns | Revised ns | Paired time change vs 0.5.1 |
| --- | ---: | ---: | ---: | ---: |
| Null | 1 | 240.58 | 225.48 | −6.09% [−7.19, −4.43] |
| Null | 2 | 240.52 | 225.78 | −5.55% [−7.33, −3.22] |
| hello, payload | 1 | 6244.60 | 2759.36 | −55.89% [−56.06, −55.68] |
| hello, payload | 2 | 6232.63 | 2762.80 | −55.70% [−56.12, −55.41] |

Both launch orders agreed in both series. For null labels, median repeat
variation was 0.73% and 0.68% on 0.5.1, 2.76% and 2.25% on the revision.
Individual repeats moved as much as 8.33% on the revision. Restricting
the comparison to batches 3–9 still gives −6.22% and −6.12% for null
and −55.84% and −55.61% with text.

Against unchanged develop, null time fell 98.07% and 98.09%, text
86.77% and 86.83%. See [the full comparisons](#matched-storage-runs)
for all intervals, orders and repeat variation.

## Other operations

The first five rows revisit the [five slower controls](../README.md#other-operations).
A sixth, single get with text, was previously unresolved against develop
and now shows a loss. Each of these six still beats 0.5.1.

| Control | Revised vs develop, series 1 / 2 | Revised vs 0.5.1, series 1 / 2 |
| --- | ---: | ---: |
| get-null | −1.00% / −1.20% | −5.62% / −5.64% |
| item-text | +3.65% / +2.91% | −4.51% / −2.95% |
| vector-null | +2.13% / +1.78% (unresolved) | −82.04% / −81.82% |
| vector-text | +4.42% / +4.42% | −73.31% / −73.33% |
| batch-text | +7.08% / +7.08% | −81.82% / −81.78% |
| get-text | +3.49% / +2.75% | −7.55% / −7.70% |

Both one-row takes and the null item callback still trail 0.5.1 by
7.23–7.60%, 1.66–1.96% and 10.64–10.91% for take-null, take-text
and item-null respectively. Against develop, take-null and batch-null
were unresolved, take-text and item-null improved. Batch-null beat 0.5.1.

## Direct comparison with the reviewed build

The new native code reduced null slice time 11.38% and 10.71% with
identical Kotlin JARs. The text slice change was unresolved (−1.05%,
−1.20%). Batches 3–9 alone show a small text gain, but the first
full-series interval includes zero. The measurement combines both
temporary buffers and the JNI reader changes.

Single get with text (+3.11%, +2.70%) and the null batch callback
(+1.40%, +2.18%) lost ground in this comparison. Single get and item
callback without text improved. The remaining six controls were
unresolved. Of the 32 generated JNI functions in the storage fixture,
only the two slice setters changed from the reviewed build. The control
entry points stayed byte-for-byte identical in generated source. This
mixed workload cannot separate native code layout, allocation or GC
effects from changes in surrounding work.

## Where the time went

The [review](https://github.com/milyin/prebindgen/pull/1120#issuecomment-7899956317)
confirmed a 12–15 ns loss with null labels on the [first packed version](../README.md).
The public caller already took a single snapshot. With a frame prepared
ahead of time, Rust still allocated a vector for the frame copy and
another for the reconstructed slice before the source cloned the rows.

The following diagnostic used 16 null labels. Each cell gives the median
of six JVM medians in ns per call, followed by their range. The rows are
separate experiments. Only the last one times the whole public wrapper.

| Work included | [Reviewed](parts-reviewed.csv) | [Revised](parts-revised.csv) |
| --- | ---: | ---: |
| Kotlin list snapshot | 54.59 (53.74–57.60) | 54.96 (54.42–56.87) |
| Snapshot and frame packing | 132.75 (124.54–138.39) | 131.06 (126.27–136.50) |
| Prepared frame through JNI region copy | 57.89 (56.32–59.02) | 47.70 (46.39–47.83) |
| Prepared frame through validation, reconstruction and drop | 101.28 (100.38–102.95) | 73.06 (71.96–74.73) |
| Prepared frame through storage replacement | 143.48 (140.64–145.31) | 121.47 (120.10–123.44) |
| Public slice replacement | 243.11 (236.50–251.46) | 228.23 (224.55–235.77) |

On the reviewed build, packing added roughly 78 ns over the snapshot.
On the prepared-frame path, row reconstruction added about 43 ns over
transfer. Calling the source added about 42 ns more, including the
required clone and release of the previous vector. On the revised build,
the corresponding differences were about 76, 25 and 48 ns. Transfer
itself fell about 10 ns. The improvement was visible before the storage
operation, with little movement in Kotlin. These differences are estimates
across distinct call sites. Inlining, escape analysis, black boxes, the
volatile sink and allocation patterns differ. The experiments cannot
assign a precise cost to a single allocation or clone, and the times do
not add up to the public call. Use the matched storage runs below for
performance conclusions.

[The probe](probe.py) copies the generated packer and native entry points
into disposable archives. Snapshot and pack publish to a volatile sink.
The three prepared-frame cases keep the handle lock and return capture.
The first two stop at a Rust black box over the bytes or decoded slice.
The third uses the original JNI entry point and the unchanged
[borrow and clone](../../../perftest-flat/src/labelled_storage.rs).
The probe checks storage before timing and after each batch. Each build
passed a separate checked JVM. Six rotations start a fresh JVM per mode
with 10 warmups and nine measured batches of 50,000 calls. The CSV
columns ns1 through ns9 are batch totals. Divide each row median by
50,000 before taking the median and range by mode. The two builds
ran separately, with the reviewed probe before the change.

## Native temporaries

[InputFrame](../../../../prebindgen-jni-runtime/src/bulk.rs) supplies
1 KiB of uninitialized byte storage per packed slice argument. The JNI
reader validates the used length against the actual array and checks for
an exception after copying the region, before exposing the initialized
bytes. Owned inputs still receive a vector. Unconditionally reconstructed
borrowed slices use a separate 1 KiB
[InputBuffer](../../../../prebindgen-runtime/src/input.rs). Its guard drops
exactly the initialized rows even on early return. Each buffer falls back
to a vector independently. The validated frame copy stays live through the
call. No JVM array is pinned, and calls share no scratch space.

The two buffers trade stack space for fewer short-lived allocations.
Stack consumption scales with the number of such arguments and nesting.
Text fields and storage ownership can still require allocations. There
is no special case for a label type, count or storage function. The
Kotlin snapshot, locks, validation, source and fallback rules described
[in the first comparison](../README.md#what-changed) still apply.

## Reproduction

Use the [same host settings and tools](../README.md#reproduction), cached
dependencies and fresh destinations. Run from the repository root with
CPU 4 available. Run each command to completion before starting the next.

```bash
d=examples/bench-jni-storage/slice/recovery
bash "$d/parts.sh" target/parts-reviewed 4be38bb7b77e1fcd0c1acedf3fa806ae992315e7
bash "$d/parts.sh" target/parts-revised a59dec92d67208b93c3afe711002d7512c88137f
bash "$d/reproduce.sh" target/slice-recovery
```

The diagnostic JAR has SHA-256
`1b4810ede8144c9c34d7c46b7d4413565c0b125e60fbe2cba7f32c62d1aefa8f`
on both builds. Instrumented native SHA-256 values are
`c0472cebc97cab1cee4f9d3a056fab520540699bbe55d59440d6ef62af5b7008`
and `963aaf1665824ef318f20ab5c69e663dbb54121fb0ab6db0f7a97c5558cd6082`
respectively. None of the storage timings below use instrumented binaries.

[The storage script](reproduce.sh) builds clean archives with the saved
A lock for 0.5.1 and B lock otherwise. It uses
`cargo build --locked --offline --release -p perftest-kotlin`, the shipped
handlers and [compile.sh](../../compile.sh) with unchanged [Bench.kt](../../Bench.kt).
This repeat reused the exact baseline, develop and reviewed artifacts
from the [first runs](../README.md#reproduction). The reviewed head
added measurements to the timed code at `07607d589`. The revised
diagnostic revision adds tests and generated snapshots to `b36914151`.
The release generator output matched those snapshots byte for byte.

| Build | Revision | bench.jar SHA-256 | libperftest_kotlin.so SHA-256 |
| --- | --- | --- | --- |
| 0.5.1 | `5e149f869710dfb71162c5af854c20e3ccb44cef` | `fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` | `4aed688e713be7c8141882a176f0673c7e2df2eeb56827a5df4fc9037e76845a` |
| develop | `2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0` | `382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc` | `c76e27315af76c594d80e6812583d5968bc7531a42e6db78c1ee8569bcecb2bd` |
| reviewed | `07607d5890a80a3926f586fdf971b3c2ea6db258` | `48a173f111bb76878df15fee0ad28da910d48ec63da5deddfa65e7fe750562d9` | `fd39a8c4da38f72228369438626eb64db530662d02ba3424cdc319057ff2ad0b` |
| revised | `b36914151afeba922b5257b2245ad83bf2ceacdc` | `48a173f111bb76878df15fee0ad28da910d48ec63da5deddfa65e7fe750562d9` | `70b4ac7ccab7069b8820326d14ae0e1974e8cc27d3872936d0fa58da6957c11d` |

## Correctness and owned controls

The [earlier checks and commands](../README.md#checks-and-owned-controls)
apply with workspace-wide Clippy checks.
Run `cargo clippy --offline --workspace --all-targets -- -D warnings`.
For the owned control use the
same baseline and develop, and revision
`2e52e00baf893539c2a7081189dbf71501bee1f6` for the candidate.
That revision adds the probe scripts to the revised diagnostic revision.

Formatting, Clippy, 828 workspace tests, all 519 generated files and
`SANITIZE=1 python3 examples/check.py` passed. The boundary run includes
the compiler test, sanitized C and checked JNI. The expanded
[storage checks](../../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
reject a used length beyond the byte array, invalid UTF-8 and truncation
on the last label after earlier boxes have been built. Two and 64 rows
exercise local and spilled storage. The checks verify unchanged storage
and subsequent clear, alongside the 5,000-row ordered mixed list, single
read, caller reuse, Unicode, empty values and error recovery.

The revised owned fixture passed checked JNI and printed `INPUT OK` for
the separate input check. The [directional](directions.json) and
[echo](calls.json) runs reused the earlier baseline and develop artifacts.
The medians below use six fresh JVMs per build per suite in rotating
order, in ns per 16 rows. The JSON files include all samples, hashes and
other cases. The native hash can vary with checkout location. These
short runs use different fields and ownership from the storage comparison.

| Owned case | 0.5.1 | develop | revised |
| --- | ---: | ---: | ---: |
| batchInNull | 237.81 | 225.38 | 210.89 |
| batchInString | 5326.03 | 1732.37 | 1817.17 |
| batchOutNull | 2863.88 | 550.66 | 552.17 |
| batchOutString | 6652.34 | 1742.89 | 1733.12 |
| batchNull | 2555.30 | 759.38 | 749.15 |
| batchString | 10853.27 | 3403.56 | 3378.06 |

All six 16-row medians beat 0.5.1. Owned text input was 4.9% slower
than develop in this rotation. The short design does not establish a
direction for small changes and does not measure storage replacement.

## Matched storage runs

Each comparison passed a separate checked JVM on each side before
128 fresh timed JVMs. No builds or other benchmarks were launched
alongside them. [measure.py](../../measure.py) verified artifact identity
before every round and after timing. Both series keep 16 balanced
ABBA/BAAB rounds, all 12 operations and all nine measured batches.

Use the [fixed decision rule](../../README.md#protocol-fixed-before-timing)
and [table definitions](../README.md#storage-comparisons). Positive values
mean slower. Intervals use ranks 4 and 13 of the round scores. AB and BA
split the orders. Repeat columns show the median (maximum) absolute change
within a round for the same build. Unresolved results cannot establish
equality. Estimates are host-specific and share artifacts. They can reflect
code layout, JVM warmup and the mix of operations as well as converter work.
Intervals apply to each case separately.

Recompute a table with `python3 -B examples/bench-jni-storage/summarize.py FILE`.
Add `--pairs` for the individual comparisons or `--late` for batches 3–9.

### A = 0.5.1, B = revised

[Raw samples](baseline.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.98 | 29.95 | +7.23 [+6.73, +8.14] | +6.96 | +7.81 | 1.12 (4.17) | 0.96 (9.30) | loss |
| take-null | 2 | 27.82 | 29.97 | +7.60 [+6.47, +9.15] | +8.03 | +6.88 | 0.91 (3.48) | 0.90 (10.10) | loss |
| take-text | 1 | 353.29 | 359.12 | +1.66 [+0.44, +3.01] | +0.87 | +2.76 | 1.13 (3.19) | 2.27 (9.28) | loss |
| take-text | 2 | 351.63 | 358.19 | +1.96 [+0.56, +3.56] | +1.79 | +2.03 | 0.98 (3.94) | 0.91 (9.46) | loss |
| get-null | 1 | 161.52 | 152.15 | -5.62 [-6.28, -5.16] | -5.67 | -5.50 | 0.73 (3.96) | 1.04 (1.66) | gain |
| get-null | 2 | 160.71 | 152.00 | -5.64 [-5.98, -4.73] | -5.35 | -5.99 | 0.96 (2.82) | 0.67 (5.33) | gain |
| get-text | 1 | 403.57 | 375.58 | -7.55 [-9.05, -6.58] | -8.65 | -6.92 | 1.21 (5.24) | 1.72 (6.28) | gain |
| get-text | 2 | 404.43 | 372.09 | -7.70 [-9.25, -6.41] | -8.68 | -7.14 | 1.61 (4.49) | 1.99 (7.25) | gain |
| item-null | 1 | 149.59 | 165.73 | +10.91 [+9.36, +12.40] | +10.54 | +10.30 | 1.18 (3.98) | 2.15 (8.15) | loss |
| item-null | 2 | 148.83 | 164.98 | +10.64 [+10.11, +11.87] | +10.59 | +11.24 | 1.18 (5.50) | 1.14 (5.11) | loss |
| item-text | 1 | 399.49 | 384.18 | -4.51 [-5.31, -3.65] | -4.85 | -3.85 | 2.18 (4.32) | 1.49 (4.27) | gain |
| item-text | 2 | 396.98 | 382.49 | -2.95 [-5.44, -1.96] | -3.51 | -2.91 | 1.38 (5.16) | 0.95 (10.19) | gain |
| slice-null | 1 | 240.58 | 225.48 | -6.09 [-7.19, -4.43] | -6.80 | -5.51 | 0.73 (3.06) | 2.76 (6.49) | gain |
| slice-null | 2 | 240.52 | 225.78 | -5.55 [-7.33, -3.22] | -5.70 | -6.70 | 0.68 (2.07) | 2.25 (8.33) | gain |
| slice-text | 1 | 6244.60 | 2759.36 | -55.89 [-56.06, -55.68] | -55.96 | -55.78 | 1.11 (2.92) | 0.55 (2.52) | gain |
| slice-text | 2 | 6232.63 | 2762.80 | -55.70 [-56.12, -55.41] | -55.73 | -55.75 | 1.17 (2.55) | 0.70 (9.62) | gain |
| vector-null | 1 | 2742.17 | 492.69 | -82.04 [-82.21, -81.82] | -82.13 | -81.93 | 0.99 (2.66) | 2.41 (4.03) | gain |
| vector-null | 2 | 2726.14 | 492.47 | -81.82 [-82.11, -81.47] | -81.95 | -81.62 | 0.82 (3.44) | 2.27 (9.61) | gain |
| vector-text | 1 | 6994.80 | 1856.24 | -73.31 [-73.70, -73.09] | -73.44 | -73.42 | 0.59 (3.59) | 0.77 (4.58) | gain |
| vector-text | 2 | 6929.95 | 1845.12 | -73.33 [-73.75, -72.91] | -73.37 | -73.23 | 1.06 (4.69) | 1.82 (10.47) | gain |
| batch-null | 1 | 4134.88 | 656.92 | -84.15 [-84.26, -83.81] | -84.11 | -83.92 | 1.39 (4.54) | 1.51 (4.66) | gain |
| batch-null | 2 | 4106.49 | 653.72 | -84.03 [-84.22, -83.82] | -83.98 | -84.19 | 1.09 (6.19) | 2.59 (34.07) | gain |
| batch-text | 1 | 8061.08 | 1465.94 | -81.82 [-82.01, -81.64] | -81.93 | -81.71 | 0.85 (3.70) | 1.27 (3.10) | gain |
| batch-text | 2 | 7994.28 | 1458.69 | -81.78 [-82.13, -81.57] | -81.92 | -81.78 | 1.26 (4.77) | 1.75 (8.97) | gain |

### A = unchanged develop, B = revised

[Raw samples](develop.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 29.93 | 29.95 | -0.25 [-2.61, +1.48] | +0.08 | +0.35 | 2.12 (12.58) | 0.54 (13.27) | unresolved |
| take-null | 2 | 29.91 | 29.99 | +0.01 [-0.97, +2.06] | +0.02 | -0.06 | 1.40 (51.94) | 0.81 (10.73) | unresolved |
| take-text | 1 | 368.23 | 358.74 | -2.20 [-2.99, -1.52] | -2.55 | -2.14 | 0.73 (4.47) | 1.45 (4.38) | gain |
| take-text | 2 | 367.22 | 357.97 | -2.60 [-3.45, -1.63] | -3.42 | -2.12 | 0.86 (3.52) | 0.57 (7.24) | gain |
| get-null | 1 | 154.08 | 152.45 | -1.00 [-1.68, -0.57] | -0.80 | -1.14 | 1.30 (7.31) | 0.93 (3.17) | gain |
| get-null | 2 | 153.82 | 152.04 | -1.20 [-2.27, -0.66] | -0.80 | -1.42 | 0.96 (5.16) | 1.04 (3.22) | gain |
| get-text | 1 | 360.87 | 373.20 | +3.49 [+2.40, +4.20] | +3.70 | +2.92 | 1.33 (7.80) | 1.81 (3.96) | loss |
| get-text | 2 | 362.00 | 370.70 | +2.75 [+0.82, +4.19] | +2.97 | +3.16 | 2.29 (8.53) | 1.10 (12.97) | loss |
| item-null | 1 | 175.67 | 164.31 | -6.90 [-7.63, -5.97] | -7.51 | -6.13 | 1.89 (10.76) | 0.85 (12.01) | gain |
| item-null | 2 | 175.92 | 164.45 | -6.15 [-8.24, -5.30] | -5.93 | -7.15 | 0.80 (6.07) | 1.50 (18.07) | gain |
| item-text | 1 | 369.39 | 383.37 | +3.65 [+2.08, +4.73] | +2.98 | +4.34 | 0.99 (6.47) | 1.31 (3.85) | loss |
| item-text | 2 | 369.83 | 380.51 | +2.91 [+1.95, +3.99] | +2.75 | +3.24 | 1.13 (3.22) | 1.34 (3.13) | loss |
| slice-null | 1 | 11812.99 | 226.34 | -98.07 [-98.10, -98.03] | -98.06 | -98.09 | 1.18 (2.93) | 1.80 (6.75) | gain |
| slice-null | 2 | 11809.52 | 224.84 | -98.09 [-98.11, -98.08] | -98.10 | -98.09 | 0.45 (1.91) | 1.70 (7.60) | gain |
| slice-text | 1 | 20780.62 | 2758.87 | -86.77 [-86.95, -86.64] | -86.74 | -86.72 | 0.95 (2.75) | 0.99 (3.15) | gain |
| slice-text | 2 | 20919.85 | 2748.73 | -86.83 [-86.94, -86.74] | -86.88 | -86.80 | 1.26 (3.96) | 0.85 (1.91) | gain |
| vector-null | 1 | 482.90 | 495.07 | +2.13 [+0.27, +2.96] | +2.14 | +1.50 | 1.17 (6.38) | 1.40 (4.70) | unresolved |
| vector-null | 2 | 488.06 | 493.62 | +1.78 [-0.16, +2.57] | +1.05 | +1.50 | 1.87 (4.82) | 2.10 (8.44) | unresolved |
| vector-text | 1 | 1764.05 | 1850.77 | +4.42 [+3.53, +5.54] | +4.09 | +5.33 | 1.44 (4.68) | 1.18 (3.95) | loss |
| vector-text | 2 | 1761.15 | 1842.30 | +4.42 [+3.13, +5.88] | +4.62 | +5.12 | 0.93 (6.44) | 1.33 (3.80) | loss |
| batch-null | 1 | 652.34 | 660.53 | +1.69 [-0.08, +3.24] | +2.44 | +0.71 | 1.67 (4.92) | 1.73 (18.33) | unresolved |
| batch-null | 2 | 653.51 | 655.95 | +0.19 [-0.66, +1.20] | +0.11 | +0.49 | 0.63 (3.14) | 1.78 (3.82) | unresolved |
| batch-text | 1 | 1362.80 | 1461.06 | +7.08 [+6.30, +8.47] | +6.42 | +7.24 | 1.37 (4.45) | 2.21 (4.66) | loss |
| batch-text | 2 | 1362.45 | 1456.88 | +7.08 [+5.75, +7.93] | +6.76 | +7.26 | 1.39 (5.10) | 1.07 (3.43) | loss |

### A = reviewed packed build, B = revised

[Raw samples](buffers.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 30.00 | 29.96 | -0.17 [-0.75, +0.46] | -0.12 | -0.53 | 1.26 (4.46) | 1.24 (4.10) | unresolved |
| take-null | 2 | 29.89 | 29.91 | +0.11 [-1.15, +1.40] | +0.05 | +0.69 | 0.97 (4.04) | 1.16 (5.37) | unresolved |
| take-text | 1 | 364.14 | 358.81 | -1.60 [-2.27, -0.63] | -1.53 | -1.22 | 1.89 (3.76) | 1.66 (3.82) | unresolved |
| take-text | 2 | 364.69 | 359.41 | -1.47 [-2.81, +0.22] | -1.95 | -0.59 | 1.39 (5.31) | 1.38 (5.72) | unresolved |
| get-null | 1 | 157.27 | 152.11 | -3.34 [-3.96, -2.28] | -2.76 | -4.01 | 1.35 (3.31) | 0.69 (2.21) | gain |
| get-null | 2 | 157.03 | 152.51 | -3.03 [-3.74, -2.23] | -3.17 | -3.43 | 0.89 (2.39) | 1.18 (3.02) | gain |
| get-text | 1 | 361.74 | 372.72 | +3.11 [+2.19, +4.11] | +3.04 | +2.85 | 1.17 (4.24) | 0.98 (5.13) | loss |
| get-text | 2 | 362.96 | 370.58 | +2.70 [+0.53, +3.23] | +2.52 | +2.16 | 0.93 (9.08) | 1.33 (3.03) | loss |
| item-null | 1 | 168.86 | 165.17 | -2.54 [-3.23, -1.13] | -2.51 | -1.92 | 1.10 (7.25) | 1.09 (9.56) | gain |
| item-null | 2 | 168.72 | 164.40 | -2.47 [-3.48, -0.13] | -1.80 | -2.53 | 1.56 (5.65) | 0.91 (10.62) | gain |
| item-text | 1 | 377.23 | 383.73 | +1.16 [+0.72, +2.55] | +0.97 | +1.49 | 1.02 (5.63) | 0.65 (4.04) | unresolved |
| item-text | 2 | 380.19 | 382.71 | +0.51 [-0.10, +2.08] | +1.57 | +0.72 | 1.14 (5.14) | 1.54 (3.18) | unresolved |
| slice-null | 1 | 256.66 | 226.72 | -11.38 [-13.51, -10.28] | -11.26 | -10.04 | 2.81 (7.02) | 3.56 (7.07) | gain |
| slice-null | 2 | 254.28 | 226.08 | -10.71 [-11.89, -9.16] | -11.15 | -10.14 | 2.53 (10.28) | 0.60 (8.36) | gain |
| slice-text | 1 | 2778.30 | 2748.32 | -1.05 [-1.92, +0.08] | -0.80 | -1.05 | 1.11 (3.00) | 1.12 (3.66) | unresolved |
| slice-text | 2 | 2788.19 | 2744.94 | -1.20 [-1.98, -0.66] | -1.28 | -1.14 | 1.25 (2.18) | 0.65 (3.03) | unresolved |
| vector-null | 1 | 494.80 | 494.96 | -0.55 [-1.52, +1.53] | +0.69 | -0.93 | 2.27 (6.17) | 1.44 (3.15) | unresolved |
| vector-null | 2 | 494.86 | 491.72 | -0.51 [-1.94, +1.24] | -0.18 | -1.00 | 2.10 (5.86) | 1.37 (10.57) | unresolved |
| vector-text | 1 | 1836.34 | 1847.90 | +0.76 [-1.04, +1.80] | +0.62 | +1.50 | 1.62 (7.43) | 1.90 (4.21) | unresolved |
| vector-text | 2 | 1831.68 | 1850.01 | +0.48 [-1.03, +1.81] | +0.80 | +0.98 | 1.23 (13.73) | 0.56 (3.24) | unresolved |
| batch-null | 1 | 645.66 | 652.78 | +1.40 [+0.07, +3.18] | +1.92 | +1.48 | 2.24 (5.46) | 1.48 (7.85) | loss |
| batch-null | 2 | 647.69 | 658.96 | +2.18 [+0.41, +4.78] | +1.52 | +2.46 | 1.66 (6.71) | 1.86 (25.84) | loss |
| batch-text | 1 | 1451.31 | 1462.77 | +0.86 [+0.16, +1.83] | +0.93 | +0.88 | 2.30 (10.38) | 1.61 (5.59) | unresolved |
| batch-text | 2 | 1449.61 | 1462.63 | +0.40 [-0.24, +2.09] | +1.02 | +0.81 | 1.72 (6.91) | 1.37 (5.12) | unresolved |

# Replacing 16 rows on integrated develop

**C callers reusing a heap array still lose time on the 106-byte
build with null labels.** In the first quiet series,
`storage_put_slice(s, batch, n)` took 50.10 ns on 0.5.1 and
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
took 52.70 ns on integrated develop. The second series went from
49.21 to 51.95 ns. The caller retains the array on both releases.

The build lengths below count bytes in the absolute source directory
name. Both comparisons use ordinary release links.

## Paired results

Positive means slower on develop. Each pair of percentages gives the
first and second quiet series. A direction needs at least 14 of 16
rounds agreeing and an absolute paired change larger than repeat p90
in each series. The [full tables](tables.md) show order splits, thread
time, noise, host activity and the [two-series decisions](tables.md#both-quiet-series).

| Source bytes | Caller | Null change | Null result | Text change | Text result |
|---:|---|---:|---|---:|---|
| 106 | Heap | +5.39 / +5.42% | Loss | +0.32 / +0.84% | Inconclusive |
| 106 | Control | +6.54 / +6.57% | Loss | +2.27 / +1.14% | Inconclusive |
| 119 | Heap | −17.19 / −17.22% | Gain | −0.66 / −1.44% | Inconclusive |
| 119 | Control | −18.16 / −18.26% | Gain | −1.66 / −1.37% | Inconclusive |

**Losses at 106 bytes.** Each unlabelled caller was slower in 31 of
32 rounds. Both orders and thread time agree. The first heap result
cleared narrowly (+5.39% against 5.23% noise). The second cleared
against 2.73%. Both control changes exceeded repeat p90 of 3.83% and
4.81%. This reproduces the direction of the [independent control
review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
on fresh binaries. The loss now also clears twice for the original
heap pattern, which was [previously unresolved](../../README.md#results).

**Gains at 119 bytes.** The unlabelled heap caller favored develop in
31 of 32 rounds and the control in all 32. Both launch orders and
thread time agree. The 106-byte loss still stands.

**Text remains inconclusive.** No paired text change exceeded repeat
noise. Even the 119-byte control, faster in 29 of 32 rounds, changed
by less than 2% against over 7% noise in each series.

All eight attempts qualified on the shared i7-7700K. Sibling CPU 7
was 2.14–6.18% busy during the series on CPU 3. No exclusions were
needed. The [archive](results) retains all 1,024 launches and 96
counter rows. Short bursts remain possible.

## What changed in the links

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).
B is [integrated develop at the encoding merge](https://github.com/milyin/prebindgen/commit/b05a6753b4a787db0ca97c223be0ae707322d041).
The old benchmark lock blocked Cargo before it could build B.
The [new lock](method.md#resolve-and-build) accounts for one Kotlin
build dependency and leaves the C dependency tree unchanged.
The writer, generators and clients are unchanged.

Each row links to the disassembly of the actual release library used
by both callers.
Addresses are hexadecimal. Parentheses give writer offsets modulo 64.

| Source bytes | Release | C entry | Rust writer | Changed instruction vs earlier link |
|---:|---|---|---|---|
| 106 | [A](results/106/legacy.txt) | 14550 | 14b10 (16) | Entry +0x8f |
| 106 | [B](results/106/develop.txt) | 74770 | 8a730 (48) | Entry +0xd2 |
| 119 | [A](results/119/legacy.txt) | 14560 | 14b20 (32) | None |
| 119 | [B](results/119/develop.txt) | 747c0 | 8a780 (0) | Entry +0xd2 |

All four entry and writer addresses match the [preceding release
links](../extend/results). Each 604-byte Rust body matches its own
earlier listing byte for byte. The only changed instructions load a
message address on a panic path. Both caller loops and the successful
entry paths match. The [106-byte](results/106/links.json) and
[119-byte](results/119/links.json) records include full library
hashes, which differ from the previous builds. These whole-call
measurements cannot isolate a particular instruction or establish
that placement alone caused the differences.

## What the clients own

The [heap caller](../../heap.c) reuses the 0.5.1 benchmark's array.
Each present label has 14 bytes. After calibration it restores the prior
contents, so the first null write releases 16 text rows and the first
text write replaces one null row. The [control](../../../../../../driver.c)
embeds its array, uses 13-byte labels and always replaces like with
like. Both include the independent copy and release of the previous
contents in the timed call. Input setup and final cleanup are outside
timing.

Separate optimized and ASan/UBSan clients with leak detection passed
against all four release Rust libraries. The heap checks reuse and
release the input, check independent ordered snapshots, replace text
with null, clear storage and check saved rows after destruction.
[Additional checks](../../../ownership.c) cover mixed labels including
empty text. The [clear checks](../../../../../empty/clear.c) exercise both
null and live pointers for empty loans.

| Batch | Allocations | Frees | Reallocations | Heap bytes | Control bytes |
|---|---:|---:|---:|---:|---:|
| Empty | 0 | 0 | 0 | 0 | 0 |
| 16 null | 1 | 1 | 0 | 640 | 640 |
| 16 text | 33 | 33 | 0 | 1,248 | 1,232 |

Both releases gave the same counts per replacement. Separate counter
processes each made 1,000 calls after warmup. Each label adds a 24-byte
owner and a string buffer. Heap input allocation and release were
checked separately. [Commands and replay](method.md) cover the lock,
release builds, code comparison, checks and timings.

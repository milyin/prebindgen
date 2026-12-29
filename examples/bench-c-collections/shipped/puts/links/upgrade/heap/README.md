# Reusing a heap array for 16-row C writes

C callers reusing one heap array saw slower unlabelled writes in
31 of 32 quiet rounds on the 106-byte build. In the first quiet series
`storage_put_slice(s, batch, n)` took 48.71 ns on 0.5.1 and
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
took 51.67 ns on develop. **The slowdown points in the same direction
as the review, but only one series exceeded repeat noise.** The
119-byte build favored develop.

The [writer hint experiment](inline/README.md) tests whether the
compiler can combine the Rust writer with the generated entry on
these two builds. It also checks the effect on C reads and Kotlin.

## Results

The table shows paired changes and same-build noise for the two
quiet series in order. Positive means slower on develop. The
[full tables](tables.md) retain every attempt and show which
individual series cleared.

| Root bytes | Caller | Quiet series | Null change | Null p90 | Null result | Text change |
|---:|---|---|---:|---:|---|---:|
| 106 | Heap | 2, 3 | +5.60 / +6.41% | 4.76 / 11.82% | Unresolved | +0.62 / −0.22% |
| 106 | Control | 2, 3 | +7.58 / +6.75% | 23.88 / 5.67% | Unresolved | +1.88 / +0.95% |
| 119 | Heap | 1, 3 | −17.93 / −17.91% | 11.63 / 17.25% | Gain | −0.68 / −0.79% |
| 119 | Control | 1, 2 | −17.21 / −18.05% | 8.23 / 5.26% | Gain | −0.61 / −1.01% |

**Losses.** No new comparison cleared twice as a loss. The
[independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
found slower unlabelled writes in 44 of 48 rounds with the control
at 16/48. Its paired changes were +9.84%, +8.98% and +10.08%.
Series 1 and 3 cleared. The [earlier in-place control](../README.md#results)
also lost at 106 bytes (+6.87% and +7.47%). Those results stand.

**Unresolved.** At 106 bytes both callers were slower without labels
in 31 of 32 quiet rounds each. Both orders and thread times agree
on direction. The heap caller cleared only in series 2 and the
control only in series 3. Combining successes across callers
would change the comparison. All text comparisons remain unresolved.

**Gains.** At 119 bytes both unlabelled comparisons cleared twice
at writer offsets 32/0. The heap caller favored develop in 31 of
32 rounds and the control in all 32. The second quiet heap series
cleared narrowly (17.91% against 17.25%). The sign changes across
builds even with register arguments on both sides. A gain in this
layout cannot establish release recovery or explain the cost at 16/48.

## What the two callers measure

[0.5.1](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L316-L329)
allocates one array before timing and frees it after the loop. The
[heap client](heap.c) takes the length from the command line. Each
of the 16 rows has ID and sequence equal to its index, value 3.5,
a true flag and either no label or its own owner of `hello, payload`
(14 bytes). Storage clones each batch and drops the previous one.

The original [last scalar callback](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L294-L309)
leaves a single null-labelled row with ID 55 and sequence 5.
[The vector benchmark](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L383-L391)
runs text then null on that same storage. We launch the variants
independently to balance order. The first of 100 untimed warmups
writes to empty storage. Calibration doubles the call count until
a block reaches 50 ms, then the measurement uses twice that many
calls. **After calibration** the heap client restores the original
prior contents outside timing. The first timed text write replaces
the one null row. The first timed null write releases a full batch
of 16 text rows. Each subsequent write replaces like with like.
This reproduces the transitions without replaying the entire scalar
benchmark or its allocator history.

The [unchanged control](../../../../driver.c#L150-L152) embeds
the array in a case, uses different scalar fields and 13-byte labels,
and seeds the same batch before warmup. Its first timed replacement
is like for like. Both clients use `3 16 0 100` and `3 16 1 100`.
Only the loop is timed. Differences between clients include row data,
allocation history, initial state and code placement. Comparing their
release changes cannot isolate a single one of those factors.

## Linked loops and builds

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [reviewed develop](https://github.com/milyin/prebindgen/commit/2d3c591fdfcca05bdeabc19e064c27f67738f98f).
At each length the [in-place builder](../build.py) built A from
a clean Git archive, saved its outputs and deleted the build tree
before building B at exactly the same absolute name. Both clients
used the **same four ordinary release libraries** through symlinks.
Generated headers and Rust matched their pins. Each launch checks
its loaded library with `dladdr` and file identity. The sampler
checks hashes before and after each series.

The [106-byte](results/106/trace.json) and [119-byte](results/119/trace.json)
traces include normalized loop bytes, indirect slots, wrapper paths
and writer hashes. The library hashes differ from the
[previous builds](../README.md#following-the-linked-call).
The control code sections and full prior traces reproduced exactly,
including all four writer addresses. All normalized 604-byte writers
match. There are no changes to generated code, storage, panic paths,
link order or alignment.

| Source bytes | A wrapper → writer | B wrapper → writer | Writers mod 64 |
|---:|---|---|---|
| 106 | 0x14550 → 0x14b10 | 0x74770 → 0x8a730 | 16/48 |
| 119 | 0x14560 → 0x14b20 | 0x747c0 → 0x8a780 | 32/0 |

I also compiled the original `perftest.c` and the control with the
0.5.1 header, GCC 15.2 and `-std=gnu11 -O3 -fno-plt -c`, adding
`-DLEGACY` for the control. In `objdump -dr` the original
`bench_put_vec` loop passes length, pointer and handle from RBX,
R13 and R14 respectively, with one indirect call. The control
reloads two arguments and computes the pointer with LEA.

GCC inlined the heap loop into `main` for calibration and measurement.
Both measured loops increment R14, move length from RBX to RDX,
batch from RBP to RSI and handle from R12 to RDI, call indirectly
and compare R13 with R14 before branching back. The calls are at
0x157d on A and 0x154d on B. The 24 bytes match after masking the
four-byte displacement. The control reloads length and handle.
A computes the inline array address with LEA and calls at 0x24d3.
B passes a hoisted pointer and calls at 0x2231. Each loop has one
indirect call per write. Code elsewhere in the links can also move.

## Ownership and counts

For each library, separate optimized and ASan/UBSan C runs with
leak detection passed against release Rust. The heap check reuses
each input twice, verifying every field, distinct label owners and
unchanged pointers. It releases the input before reading two
independent ordered copies, drops one, replaces text with null,
clears with an empty loan, checks absence and destroys storage.
Both saved snapshots still pass after destruction. The two public
string APIs expose length, so the checks verify label presence and
length. The caller supplies the same literal to every text owner.

The separate counter executable checks creation and release of the
caller batch outside its 1,000 steady-state writes. For 16 rows the
one-time heap input requests the same bytes and allocation count
as one storage copy. Each series
also checks the empty case and repeats each count in two processes
per release. All frees balance and no reallocations occur.

| Per steady-state write | Allocations | Requested bytes | Frees |
|---|---:|---:|---:|
| Empty | 0 | 0 | 0 |
| Null | 1 | 640 | 1 |
| Text, control | 33 | 1,232 | 33 |
| Text, heap | 33 | 1,248 | 33 |

The array is 16 × 40 bytes. Each text row adds a 24-byte owner
and a separate 13- or 14-byte buffer. The extra byte per label
adds 16 requested bytes per write. These counts exclude the
one-off transition at the start of the timed loop.

## Timing and host activity

Each series shuffles the two label settings with seed 989 in each
of 16 rounds. Even rounds launch ABBA, odd rounds BAAB. Each launch
records calls, wall ns and thread CPU ns. The A and B columns are
medians over 32 launches each. For each round use the ratio of
the B and A means of the two wall times per call. Subtract one
and multiply by 100. Positive means slower on B.

The [paired rule](../../../../README.md#timing-protocol) requires
a median change exceeding the inclusive p90 of 32 same-side
repeat differences in magnitude (`100 × |second / first − 1|`),
with at least 14 rounds agreeing in sign. Both quiet series must
clear in the same direction. Each row in [tables.md](tables.md)
shows the decision for that series alone, quartiles, order splits,
the equivalent change for thread time and p90 of
`100 × (1 − thread / wall)`.

The shared i7-7700K ran the timings on CPU 3. Each series
waits until that CPU and sibling CPU 7 are both below 10% busy
over five seconds. The first attempt passed that check, then its
sibling rose to 40.74% busy over the series. We applied the same
10% sibling cutoff to complete windows before comparing timings.
[quiet.py](quiet.py) uses only host counters to append whole
series until each comparison has two quiet windows. All attempts
remain in [results](results), including both label settings in
excluded windows. The host CSVs include UTC, load averages and
total and idle plus I/O wait ticks before each group of four launches
and at the end. Short bursts of interference can still occur.

All 1,408 timing launches and 132 counter rows are included. CPU 7
was 2.40–6.22% busy in the eight quiet series. The excluded windows
were 106 heap 1 (40.74%), 106 control 1 (12.29%) and 119 heap 2
(10.81%). The last of these cleared for a null gain even with
interference. The quiet series also include large repeat differences.

## Reproduce

From this directory with both Git pins available, check the hashes,
shared builds, series, counts, schedules and tables. The last five
commands replay the earlier studies, including the review.

```sh
set -eo pipefail
python3 -B audit_heap.py | diff -u tables.md -
python3 -B ../audit.py | diff -u ../tables.md -
python3 -B ../../replay.py | diff -u ../../tables.md -
python3 -B ../../../../slots/forwarding/compare_calls.py | diff -u ../../../../slots/forwarding/tables.md -
python3 -B ../../../placement/placement.py
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B ../../replay.py --review
```

For fresh measurements use the [parent setup](../README.md#reproduce)
through the cache population step from the parent directory, then
return here. That fetches both locks before the offline builds. Use a fresh absolute scratch name of 86 bytes
for `ROOT` to match the measured cache length of 92 bytes. Include
upstream Rust/Cargo 1.93.1 and LLD 21.1.8 on x86-64 Linux. The
measured host used GCC 15.2, binutils 2.46, glibc 2.43 and Python
3.14.9. Binary hashes and positions can change on rebuild. Inspect
the traces for actual addresses. The loop inspection expects the
GCC 15.2 x86-64 instruction pattern. Choose a quiet SMT core.

```sh
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
python3 -B experiment.py build "$ROOT/run"
python3 -B experiment.py prepare "$ROOT/run"
python3 -B experiment.py sample "$ROOT/run" --cpu 3
python3 -B quiet.py "$ROOT/run"
python3 -B audit_heap.py "$ROOT/run/results"
```

The [builder](../build.py) uses the same legacy and adjusted
develop locks and `--release --locked --offline` with
`--config profile.release.build-override.opt-level=3`.
Both profiles report opt-level 3. The [client builder](../../../../measure.py)
uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror` with
`-DLEGACY` on A and links `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Only the counters add `-DCOUNT` and `counter.c`. Only the sanitized
clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`.
The initial two passes visit 106 then 119 bytes, running heap
then control at each length. The extra passes reuse the frozen
files. Each client's provenance includes SHA-256 hashes of the
binaries, generated files, build inputs and raw CSVs.

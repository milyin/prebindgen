# Does the C callback slowdown persist at equal offsets?

A C client receiving 16 rows without labels took longer after moving
from `storage_callback_vec(s, handler)` to
`labelled_storage_callback_vec(s, handler)`. In the [original shipped
comparison](../timings.md) the increase was 15.56%, 16.33% and 17.81%
with all 48 rounds slower. The 0.5.1 callback started 48 bytes into a
64-byte line and the develop callback started at 0. The [earlier
isolation](../../storage/callbacks/isolation/README.md) reversed the
direction by swapping offsets and matched both callbacks only at 0.

**No unlabelled loss cleared the rule at either matched offset.** In
the two repeats with both callbacks at 48, the retained batch changed
by +0.27% and +0.44%. Only 8 and 9 of 16 rounds were slower. At 0
there is a smaller question worth keeping open. Both repeats were
+2.41% with 14 slower rounds and both launch orders positive. Neither
exceeded its own same-build p90 of 12.18% and 5.87% respectively.

**Keep the unchanged workload as the release comparison.** In the
repeats it took 17.31% and 18.86% longer without labels, with 16 and
15 slower rounds. Only the first cleared noise. Both builds took about
18–19 ns per batch at 48 and 21–22 ns at 0. Placement matters on this
host. Matching at 0 puts both callbacks at the slower position. The
results give no reason to force alignment or change generated code.

Direct C showed no resolved unlabelled loss at either position. The
retained length control tended faster but did not resolve without
labels. Labelled retained batches were faster at both matched offsets
in both repeats. Those calls include a different library function for
label length and cannot settle the unlabelled case.

The experiments compare ABIs within a placement. They cannot separate
a small dispatch difference from entry register use, other code layout
changes or host noise. C owns stack rows in the direct loop and the
length check omits traversal. Subtracting these medians would not
measure dispatch. The hardware mechanism and the smaller difference
at 0 remain open.

## Shared host and repeat coverage

We kept the [two initial series](initial.md) and repeated the full
matrix after interruptions. Each group has at least two 16-round
series with low off-CPU time on the same core and binaries. All four
series are reported separately, including the noisy groups. No rounds
were removed or combined.

* For the original, retained 48, retained 0 and direct 0 groups, the
  two repeats below had off-CPU p90 at or below 0.19% in each case.
  Sibling activity still varied and same-build noise could be large.
* **Direct 48 and length** shared a group. Use the
  [two initial series](initial.md) and the first repeat for quieter
  measurements. Their sibling usage was 8.71%, 5.65% and 9.48%.
  Unlabelled direct changes were −1.41%, −0.22% and +0.43%. The
  unlabelled length changes were −7.35%, −7.85% and −6.66%. None
  cleared both criteria. Compilers became active during this group in
  the second repeat, with 80.79% sibling activity and 25–35% off-CPU
  p90. Its four rows are included below for transparency.

## Paired results

The tables below show the repeats. All four series ran on logical
CPU 2 of a shared i7-7700K on 28 December
2026 with the same frozen binaries. Before each group the runner waited
for a five-second interval with less than 10% busy time on both CPU 2
and its sibling CPU 6. Linux tick deltas exclude idle and I/O wait.
The load columns show the 1, 5 and 15 minute averages. Group intervals
include the sampler's separate Valgrind and count checks.

A and B are median wall ns per call across 32 launches each. Wall and
thread CPU changes are paired within each round. ABBA and BAAB split
the wall changes by launch order. Slower and faster count rounds for B
out of 16. The p90 column shows same-build noise. **Open** means the
change missed at least one [criterion](#timing-and-checks).
`Off CPU` gives the inclusive p90 of 100 × (1 − thread CPU / wall) over
64 launches per case. The two clocks bracket slightly different intervals.
Group links lead to raw wall and thread CPU times. Each folder also
contains separate counts and a summary with quartiles.

### First series

| Case | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | Off CPU | Slower / faster | p90 | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.582 | 4.632 | +1.74% | +2.14% | +1.43% | +1.75% | 0.02% | 13 / 3 | 26.03% | Open |
| Item | Present | 5.707 | 5.564 | -4.72% | -0.73% | -9.81% | -4.73% | 0.04% | 4 / 12 | 15.83% | Open |
| Batch | Absent | 18.395 | 21.424 | +17.31% | +17.46% | +16.88% | +17.32% | 0.01% | 16 / 0 | 7.64% | Slower |
| Batch | Present | 33.057 | 25.908 | -21.54% | -21.65% | -21.43% | -21.54% | 0.01% | 0 / 16 | 10.48% | Faster |
| Batch 48 | Absent | 18.618 | 18.576 | +0.27% | -0.08% | +0.97% | +0.71% | 0.01% | 8 / 8 | 16.88% | Open |
| Batch 48 | Present | 33.381 | 29.788 | -10.97% | -11.01% | -10.97% | -10.74% | 0.03% | 0 / 16 | 9.50% | Faster |
| Direct 48 | Absent | 16.470 | 16.530 | +0.43% | +0.12% | +1.00% | +0.43% | 0.01% | 10 / 6 | 7.94% | Open |
| Direct 48 | Present | 31.417 | 27.337 | -12.52% | -13.56% | -12.04% | -12.52% | 0.01% | 0 / 16 | 9.00% | Faster |
| Length | Absent | 3.749 | 3.492 | -6.66% | -6.83% | -6.60% | -6.66% | 0.03% | 1 / 15 | 14.71% | Open |
| Length | Present | 3.756 | 3.516 | -6.82% | -8.05% | -6.21% | -6.45% | 0.01% | 0 / 16 | 15.63% | Open |
| Batch 0 | Absent | 21.563 | 21.962 | +2.41% | +3.70% | +1.41% | +2.41% | 0.02% | 14 / 2 | 12.18% | Open |
| Batch 0 | Present | 29.982 | 25.991 | -13.13% | -11.06% | -13.85% | -13.12% | 0.01% | 0 / 16 | 4.14% | Faster |
| Direct 0 | Absent | 20.023 | 20.008 | -0.30% | -0.43% | -0.06% | -0.31% | 0.05% | 6 / 10 | 1.39% | Open |
| Direct 0 | Present | 28.130 | 24.222 | -13.84% | -13.95% | -13.81% | -13.89% | 0.02% | 2 / 14 | 7.73% | Faster |

| Group | UTC | Start load | End load | Before, CPU / sibling | Sibling during |
|---|---|---|---|---:|---:|
| [original](repeat/first/original/samples.csv) | 07:33:25–07:34:46 | 1.84 / 3.00 / 3.88 | 2.60 / 2.89 / 3.76 | 8.65% / 3.42% | 6.39% |
| [retained-48](repeat/first/retained-48/samples.csv) | 07:35:56–07:36:34 | 4.75 / 3.49 / 3.91 | 3.93 / 3.45 / 3.88 | 3.61% / 1.60% | 11.26% |
| [direct-48](repeat/first/direct-48/samples.csv) | 07:36:39–07:37:45 | 3.77 / 3.42 / 3.87 | 3.16 / 3.31 / 3.79 | 5.22% / 6.02% | 9.48% |
| [retained-0](repeat/first/retained-0/samples.csv) | 07:39:30–07:40:10 | 3.08 / 3.39 / 3.78 | 2.25 / 3.13 / 3.68 | 7.85% / 6.64% | 3.54% |
| [direct-0](repeat/first/direct-0/samples.csv) | 07:40:20–07:40:57 | 1.98 / 3.05 / 3.64 | 1.75 / 2.87 / 3.56 | 4.64% / 5.47% | 4.34% |

### Second series

| Case | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | Off CPU | Slower / faster | p90 | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.633 | 4.697 | +1.07% | +1.19% | -2.46% | +1.20% | 0.19% | 10 / 6 | 31.95% | Open |
| Item | Present | 5.803 | 5.498 | -5.59% | -5.73% | -5.47% | -5.60% | 0.04% | 2 / 14 | 12.74% | Open |
| Batch | Absent | 18.395 | 22.129 | +18.86% | +18.67% | +19.36% | +18.84% | 0.04% | 15 / 1 | 21.54% | Open |
| Batch | Present | 33.548 | 26.255 | -21.73% | -21.57% | -21.81% | -21.72% | 0.01% | 1 / 15 | 16.81% | Faster |
| Batch 48 | Absent | 18.208 | 18.215 | +0.44% | +0.05% | +0.44% | +0.44% | 0.04% | 9 / 7 | 24.93% | Open |
| Batch 48 | Present | 32.645 | 29.022 | -10.43% | -10.62% | -10.43% | -10.42% | 0.01% | 0 / 16 | 7.08% | Faster |
| Direct 48 | Absent | 28.738 | 27.498 | -1.36% | -2.22% | -1.36% | +0.05% | 25.41% | 6 / 10 | 39.52% | Open |
| Direct 48 | Present | 56.003 | 54.863 | -8.85% | -12.80% | -4.34% | -3.03% | 35.23% | 3 / 13 | 46.24% | Open |
| Length | Absent | 5.789 | 5.676 | -5.12% | -6.09% | -1.81% | -7.22% | 27.09% | 4 / 12 | 45.58% | Open |
| Length | Present | 6.106 | 5.550 | -14.71% | -14.71% | -15.08% | -7.12% | 31.18% | 3 / 13 | 53.07% | Open |
| Batch 0 | Absent | 21.401 | 21.975 | +2.41% | +2.43% | +2.41% | +2.40% | 0.01% | 14 / 2 | 5.87% | Open |
| Batch 0 | Present | 29.964 | 26.003 | -12.94% | -12.84% | -13.23% | -12.95% | 0.03% | 0 / 16 | 2.56% | Faster |
| Direct 0 | Absent | 19.901 | 19.890 | +0.21% | +0.37% | +0.15% | +0.20% | 0.03% | 10 / 6 | 1.92% | Open |
| Direct 0 | Present | 27.972 | 24.098 | -13.86% | -14.09% | -13.66% | -13.86% | 0.01% | 1 / 15 | 2.76% | Faster |

| Group | UTC | Start load | End load | Before, CPU / sibling | Sibling during |
|---|---|---|---|---:|---:|
| [original](repeat/second/original/samples.csv) | 07:41:02–07:42:23 | 1.77 / 2.85 / 3.55 | 3.15 / 2.96 / 3.52 | 7.24% / 5.31% | 10.25% |
| [retained-48](repeat/second/retained-48/samples.csv) | 07:42:28–07:43:06 | 2.90 / 2.91 / 3.50 | 2.43 / 2.79 / 3.44 | 6.65% / 7.26% | 4.09% |
| [direct-48](repeat/second/direct-48/samples.csv) | 07:43:11–07:44:25 | 2.32 / 2.76 / 3.42 | 7.04 / 4.06 / 3.82 | 2.22% / 8.23% | 80.79% |
| [retained-0](repeat/second/retained-0/samples.csv) | 07:46:00–07:46:40 | 4.77 / 4.35 / 3.97 | 2.99 / 3.94 / 3.84 | 5.95% / 5.01% | 2.43% |
| [direct-0](repeat/second/direct-0/samples.csv) | 07:46:50–07:47:26 | 2.83 / 3.88 / 3.82 | 2.20 / 3.60 / 3.73 | 5.43% / 5.04% | 0.74% |

## What ran

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [develop](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f).
These are the [shipped comparison](../README.md#build-and-verification)
pins. The same clean Git archive builder, lock snapshots and default
features produced both release libraries. The generator and library
each used optimization level 3 with debug assertions off. Generated
headers and Rust wrappers matched the snapshots at each revision.

* The [original caller](../../storage/callbacks/dispatch.c) retains
  an item or batch handler. Registration, seeding, input release and
  teardown stay outside timing. Batch sums weight each ID and optional
  label length by its one-based index. Each invocation must deliver once.
  No borrowed row or label escapes the callback. Only dropping the handler
  may drop its context, exactly once.
* For **retained 48** and **retained 0**, the same source includes
  [placement.h](../../storage/callbacks/placement.h) at compile time.
  It places only the batch callback in a separate text section with
  padding before it. This changes neither shipped library.
* For **direct 48** and **direct 0**, the [existing patch](../../storage/callbacks/controls.patch)
  applies to scratch copies only. A C function pointer calls the same
  row callback with the matching ABI. C keeps the 16 equivalent rows
  and their labels alive, then drops them and calls the context drop
  hook itself. This bypasses Rust dispatch. Present labels still call
  the corresponding library's string length function.
* **Length** registers a retained callback that checks a non-null
  pointer and length 16, counts deliveries and adds the length without
  visiting rows. It runs with the direct 48 binary. Only the row
  callback moves, so length has one comparison per label state per
  series. The weighted sums per batch are 2312 without labels and 4080
  with labels. Item sums are 7 and 20. Both length sums are 16.

## Timing and checks

Each series uses the [shipped rule](../README.md#timing-protocol) separately
for every case. The sampler shuffles cases within each group using seed
989. Each process warms up with 100 calls, doubles the call count until
at least 50 ms, then times twice that many calls. The target is nominal.
The two launches per side in each round use identical executables.
For each of 16 rounds, compute 100 × (mean B / mean A − 1) using wall
ns per call. Eight rounds run ABBA, eight BAAB, alternating. A result
needs at least 14 rounds in the median direction **and** a median
magnitude above the inclusive p90 of 32 same-build differences,
100 × |second / first − 1|. An open result can hide a smaller change.

The [runner](../offsets.py) checks artifact hashes around every group
and the library loaded by each process. Timing binaries omit the
[allocation counter](../../storage/counter.c). Count builds first
allocate and drop a string to check interception. They then measure
1,000 calls after warmup, twice per case and side in separate processes.

All 3,584 timed launches passed the delivery, checksum and context
drop checks. All 224 count samples reported zero allocations,
reallocations, bytes and frees.

Separate C ASan/UBSan builds with leak detection exercised the original
and patched sources against uninstrumented Rust release libraries.
The sanitizer builds omit placement. Valgrind 3.26.0 checked each actual timing
executable with zero errors and balanced whole-process allocations and
frees. The original and retained pairs used 89 on A and 85 on B. The
extended smoke cases in each direct pair used 195 on A and 189 on B.

## Linked instructions

ELF symbol values in the timing executables are shown as A / B. Page
relocation preserves offsets modulo 64. The [first](repeat/first/provenance.json) and
[second](repeat/second/provenance.json) repeat
records include hashes, addresses, loop bytes, tool versions, flags, checks and host samples.

| Executable pair | Batch addresses | Offsets | Other addresses |
|---|---|---|---|
| Original | 0x1d30 / 0x1d40 | 48 / 0 | Item 0x1da0 / 0x1db0 |
| Retained 48 | 0x1f30 / 0x1f30 | 48 / 48 | |
| Retained 0 | 0x1f00 / 0x1f00 | 0 / 0 | |
| Direct 48 | 0x20f0 / 0x20f0 | 48 / 48 | Caller 0x1810 and length 0x1f30 on both |
| Direct 0 | 0x20c0 / 0x20c0 | 0 / 0 | Caller 0x1810 and length 0x1f30 on both |

All ten copies of the loop from `batch+0x3e` through the back edge at
`batch+0x5e` contain the same 34 bytes. They advance 40 bytes, load the
label and ID, test the label and multiply and accumulate. The other
branch calls `string_len` or `labelled_string_len`. Argument registers
differ on entry. Direct callers load the volatile target before the
loop. Each iteration calls through r13 at 0x1841 on A and r12 at
0x184f on B, with the back edge at 0x1847 and 0x1855 respectively.
Length tests the pointer, compares against 16 and updates both counters
with a packed add and store.

The retained clients call the exported batch function indirectly. In
the libraries, the successful paths at 0x13953 and 0x73899 call through
relocations to 0x15070 and 0x8c9d0 respectively. Both flat functions
load the handler's vtable entry and jump through rcx. The closure
adapters make the final indirect jump to C at 0x13269 on A and
0x72ba7 on B. The wrappers and adapter instructions differ, even though
the unlabelled C loop matches.

## Reproduce

From the repository root with both pins in Git, replay the original
shipped archive, the earlier isolation and all four series.

```sh
bench=examples/bench-c-collections
python3 -B "$bench/shipped/repeat.py"
python3 -B "$bench/storage/callbacks/resample.py"
python3 -B "$bench/shipped/repeat_offsets.py"
```

For fresh data use x86-64 glibc Linux with Git, tar, patch, Python 3,
Rust and Cargo 1.93.1, GCC 15.2 with sanitizers, binutils and Valgrind.
The instruction checks assume this compiler layout. Source paths and
toolchains can affect hashes. Use the same environment throughout.
Omit `--offline` to fetch missing locked crates. Choose an allowed
quiet CPU and keep it for all four series.

```sh
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$bench/shipped/measure.py" --build "$out" --offline
python3 -B "$bench/shipped/offsets.py" --prepare "$out"
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
for series in first second; do
    python3 -B "$bench/shipped/offsets.py" --measure "$out" --series "$series" --cpu 2
done
python3 -B "$bench/shipped/repeat_offsets.py" --measure "$out"
```

Preparation compiles and inspects the clients and runs memory checks.
C flags are `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, plus
`-DLEGACY` for A. Diagnostic pairs add `-include placement.h` and
`-DOFFSET=48` or `-DOFFSET=0`. Separate count builds use `-DCOUNT`
and link the counter. Each series writes and replays its own grids
under `$out/offsets`. Inspect the release code in Bash with these commands.

```sh
cd "$out/callbacks"
for side in legacy develop; do
    for exe in "$side/time" {retained,direct}-{48,0}/"$side/time"; do
        objdump -dw --disassemble=batch "$exe"
    done
    objdump -d --disassemble=direct "direct-48/$side/time"
    objdump -d --disassemble=length "direct-48/$side/time"
    objdump -dC "$side/libperftest_c.so" | grep -EA16 '<(labelled_)?storage_callback_vec>:|::(labelled_)?storage_callback_vec>:|(__cbg_in_closure_payload_vec_t|labelled_batch_handler_new)::.*closure.*>:'
    readelf -rW "$side/libperftest_c.so" | grep -E '517c0 |d3c90 '
done
```

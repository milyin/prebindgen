# C slice writes and the placement of the Rust storage loop

C clients replacing 16 unlabelled rows still pay about 2.5 ns more
per call. Moving from `storage_put_slice(s, rows, n)` to
`labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, n})`
keeps the single 640-byte allocation. **The loss reproduced on the
shipped builds. Matching the position of the clone and drop code
removed the slower median at both tested offsets.**

- **Release.** Develop took 5.45%, 5.21% and 4.77% longer. The first
  and third series cleared the rule, the first by only 0.064 percentage
  points. Both launch orders agreed in all three
  series. The middle series had 12.18% same-build p90. Across series,
  45 of 48 rounds were slower. These results support the
  [earlier observation](../README.md) on this host.
- **Other writes.** Empty calls tended slower by 0.21–0.27 ns.
  Only one of six comparisons cleared the rule. No labelled 16-row
  comparison cleared it. Both remain unresolved.
- **Link order.** Keeping the original offsets (32 on 0.5.1, 48
  on develop) gave +3.28% and +3.71%, both unresolved. With both
  functions at 32 the changes were −0.71% and −1.19%, and at 48
  they were −5.11% and −1.68%. None cleared the rule. Swapping the
  offsets made develop faster in all 32 rounds (−6.46% and −6.01%).
  Only the second swap cleared noise.

The direction tracks the position of the storage loop in these
controls. They leave room for a smaller wrapper cost and do not
establish parity. The shipped workload remains the release check.
[This investigation](https://github.com/milyin/prebindgen/issues/1187)
found no safe source correction. Reordering code to make this link
faster could move the loss elsewhere. The generator, error path,
storage implementation and ABI are unchanged.

## What executes

The [unchanged caller](../../driver.c) seeds the old batch and reuses the same
input. On x86-64 Linux, both C calls pass the handle, data and length in
RDI, RSI and RDX. The timed loops call through the GOT at 0x24d3 and
0x2231. The old loop takes the address of the inline array with LEA.
The new loop copies a hoisted pointer. Neither builds a temporary row array.

The [old wrapper](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/generated/perftest.rs#L706-L727)
checks the handle and handles null data. The [new wrapper](../../../../perftest-c/generated/labelled.rs#L1133-L1174)
combines length and pointer with OR and selects the dangling pointer for
the null empty view. No allocation, per-row conversion or status check
survives on its success path. It saves and restores three registers
around the call. The panic path uses those registers. Both call the flat
function indirectly.

The [old assignment](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-flat/src/lib.rs#L250-L252)
and [new assignment](../../../../perftest-flat/src/labelled_storage.rs#L52-L54)
use `payloads.to_vec()`. Both allocate a new block, copy the five
fields at a stride of 40 bytes, clone any present boxed strings, then
drop the previous labels and free the old block. For absent labels
the clone loop branches from +0xde to +0x70 and the drop loop skips
each null owner. The 604-byte functions match in all six libraries
after masking the four-byte displacements of RIP-relative references
and direct calls. The comparison retains loop branch distances and
registers. It does not compare the code behind external calls.

| Link | 0.5.1 wrapper | 0.5.1 flat | Develop wrapper | Develop flat |
|---|---:|---:|---:|---:|
| Release | 0x9d60 | 0xa320 | 0x4e4d0 | 0x62bf0 |
| First in pair | 0x9fc0 | 0x5060 | 0x4e730 | 0x14060 |
| Second in pair | 0x9fc0 | 0x5070 | 0x4e730 | 0x14070 |

### Control design

For each ABI, [the linker driver](link.py) takes the same object files
and places two existing functions before the rest of the text. One is
the Rust storage function. The other is an unrelated function that
occupies 16 bytes with the compiler's ordinary spacing (`perftest_free`
or `perftest_primitive_f32`). Neither unrelated function runs in the
timed loop. Swapping them moves the storage code by 16 bytes within
each library. It leaves the wrapper address fixed between control
links. No alignment directive, new implementation or alternate entry
point is involved. A normal link must reproduce the original library
byte for byte. The original C time and count executables run unchanged.

These links move other code relative to the release, including the
wrapper. Compare the four orders **within** the controls. The 32/48
control checks whether the original direction survives relinking.
The two equal positions check for a residual difference across ABIs.
The 48/32 comparison checks whether the direction follows position.
Offsets are function addresses modulo 64. Each move also moves internal
branches and changes relative addresses. These tests cannot identify
a processor mechanism or measure the wrapper in isolation.

## Reading the measurements

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).
B is [unchanged develop](https://github.com/milyin/prebindgen/commit/0e75640ca82dc30f20fcb882d5326319ac417ac7)
at the start of this investigation. The intervening merges through
[the prerequisite](https://github.com/milyin/prebindgen/commit/70a47ccb21a3226fd21c1a6259257b0913fd8bda)
added benchmark work only. P denotes the release puts and L the
link-order controls (A offset, B offset). All use the
[quiet protocol](../README.md#paired-results), 16 balanced ABBA/BAAB
rounds and a nominal 100 ms target. The two empty cases are duplicates.
P2 had high same-build variation, so P3 repeats the entire series.
All attempts and rounds are included.

A and B are median wall ns per call across launches. The paired columns
use each build's mean ns per call within a round. Δ is the median
difference B − A. Change is the median of 100 × (B/A − 1), with
inclusive quartiles. ABBA, BAAB and thread CPU give the corresponding
percentage medians. A positive change means B took longer.
[The rule](../../README.md#timing-protocol) requires 14 of 16 agreeing
rounds and a larger magnitude than the inclusive p90 of 32 same-build
differences (absolute percent change from the first to second launch).
A “no” leaves the comparison unresolved.

| Series, rows, label | A ns | B ns | Δ ns | Change % [Q1, Q3] | ABBA % | BAAB % | Agree | p90 % | CPU % | Clears rule |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| P1 0 no | 8.08 | 8.31 | +0.27 | +3.36 [+2.42, +3.54] | +3.43 | +3.09 | 16 | 2.10 | +3.36 | yes |
| P1 0 yes | 8.07 | 8.30 | +0.21 | +2.59 [+1.87, +3.47] | +2.73 | +2.59 | 15 | 8.58 | +2.59 | no |
| P1 16 no | 51.18 | 54.06 | +2.79 | +5.45 [+4.48, +6.56] | +6.02 | +4.89 | 16 | 5.38 | +5.45 | yes |
| P1 16 yes | 742.11 | 744.38 | +16.74 | +2.27 [-1.96, +3.61] | +2.34 | +1.50 | 10 | 12.62 | +2.25 | no |
| P2 0 no | 8.06 | 8.29 | +0.23 | +2.82 [+2.31, +3.30] | +2.97 | +2.79 | 14 | 4.28 | +2.82 | no |
| P2 0 yes | 8.07 | 8.31 | +0.27 | +3.30 [+2.63, +4.56] | +3.06 | +4.44 | 14 | 10.61 | +3.30 | no |
| P2 16 no | 50.71 | 53.45 | +2.64 | +5.21 [+3.59, +6.84] | +5.26 | +5.19 | 14 | 12.18 | +5.22 | no |
| P2 16 yes | 735.42 | 728.07 | -6.51 | -0.89 [-1.70, +3.49] | -1.37 | -0.81 | 11 | 12.43 | -0.89 | no |
| P3 0 no | 8.10 | 8.31 | +0.22 | +2.72 [+1.73, +3.51] | +2.14 | +2.92 | 15 | 6.52 | +2.72 | no |
| P3 0 yes | 8.08 | 8.30 | +0.22 | +2.77 [+2.32, +3.42] | +2.60 | +2.96 | 15 | 7.31 | +2.77 | no |
| P3 16 no | 51.45 | 53.88 | +2.47 | +4.77 [+3.92, +5.34] | +5.12 | +4.19 | 15 | 4.46 | +4.78 | yes |
| P3 16 yes | 747.30 | 747.23 | -1.78 | -0.24 [-1.55, +2.16] | +0.12 | -0.78 | 9 | 20.66 | -0.24 | no |

| Series, offsets A–B | A ns | B ns | Δ ns | Change % [Q1, Q3] | ABBA % | BAAB % | Agree | p90 % | CPU % | Clears rule |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| L1 32–48 | 50.57 | 52.09 | +1.65 | +3.28 [+0.99, +8.47] | +3.05 | +3.48 | 12 | 14.21 | +3.28 | no |
| L1 32–32 | 50.49 | 49.91 | -0.36 | -0.71 [-1.42, +0.26] | -0.57 | -0.96 | 12 | 5.39 | -0.72 | no |
| L1 48–48 | 54.00 | 52.28 | -2.81 | -5.11 [-8.15, -0.64] | -5.50 | -4.37 | 12 | 13.54 | -5.11 | no |
| L1 48–32 | 53.13 | 49.66 | -3.45 | -6.46 [-10.67, -5.35] | -6.31 | -7.59 | 16 | 7.25 | -6.46 | no |
| L2 32–48 | 51.72 | 53.46 | +1.89 | +3.71 [+2.82, +4.43] | +4.33 | +3.46 | 16 | 4.23 | +3.72 | no |
| L2 32–32 | 51.77 | 51.05 | -0.62 | -1.19 [-1.69, +0.27] | -1.67 | -0.32 | 11 | 10.50 | -1.22 | no |
| L2 48–48 | 54.26 | 53.33 | -0.92 | -1.68 [-2.89, -0.64] | -1.13 | -2.33 | 12 | 10.40 | -1.70 | no |
| L2 48–32 | 52.97 | 49.68 | -3.17 | -6.01 [-6.63, -4.79] | -5.70 | -6.34 | 16 | 5.02 | -6.01 | yes |

### Regression controls

A separate 18 ms pass on the same release libraries includes take,
single and vector reads, and both callbacks. It uses the original
[workloads](../../README.md#timing-protocol) and rule. This single
pass provides context for the release builds. The link-order controls
measure only writes. See the [callback comparison](../../offsets/README.md)
for independent tests of the C batch callback's own placement.

Both take cases, unlabelled reads, empty vectors and labelled batch
callbacks improved beyond noise. The previously observed unlabelled
batch callback loss (+15.86%) also cleared the rule. The two labelled
reads and both single-item callbacks remain unresolved.

| Call, rows, label | A ns | B ns | Δ ns | Change % [Q1, Q3] | ABBA % | BAAB % | Agree | p90 % | CPU % | Clears rule |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| get 1 no | 7.39 | 2.92 | -4.47 | -60.08 [-60.74, -59.73] | -60.08 | -60.11 | 16 | 6.58 | -60.07 | yes |
| get 1 yes | 23.77 | 22.37 | -1.24 | -5.24 [-5.74, -4.49] | -5.47 | -5.04 | 15 | 6.99 | -5.24 | no |
| get_vec 0 no | 3.85 | 1.83 | -2.00 | -51.94 [-52.29, -51.36] | -51.86 | -51.94 | 15 | 19.96 | -51.94 | yes |
| get_vec 0 yes | 3.86 | 1.85 | -2.00 | -51.88 [-52.25, -51.26] | -51.07 | -52.20 | 16 | 7.02 | -51.88 | yes |
| get_vec 16 no | 79.31 | 58.13 | -21.08 | -26.69 [-27.91, -26.39] | -26.65 | -26.99 | 16 | 5.91 | -26.69 | yes |
| get_vec 16 yes | 756.41 | 714.31 | -39.67 | -5.25 [-5.79, -4.37] | -5.36 | -5.11 | 14 | 9.80 | -5.24 | no |
| put_by_take 1 no | 17.43 | 13.93 | -3.37 | -19.41 [-20.29, -18.34] | -19.99 | -19.15 | 15 | 9.65 | -19.41 | yes |
| put_by_take 1 yes | 44.36 | 33.99 | -11.03 | -24.76 [-25.95, -24.05] | -25.08 | -24.46 | 16 | 5.83 | -24.76 | yes |
| callback 1 no | 4.56 | 4.63 | +0.09 | +1.97 [+0.96, +4.14] | +2.17 | +1.48 | 15 | 10.98 | +1.97 | no |
| callback 1 yes | 5.76 | 5.34 | -0.32 | -5.73 [-6.59, -2.51] | -4.00 | -6.30 | 13 | 12.82 | -5.73 | no |
| callback_vec 16 no | 18.27 | 21.20 | +2.89 | +15.86 [+15.21, +16.65] | +16.20 | +15.85 | 16 | 3.03 | +15.86 | yes |
| callback_vec 16 yes | 33.50 | 26.32 | -7.22 | -21.62 [-23.44, -20.55] | -22.70 | -20.60 | 16 | 7.30 | -21.56 | yes |

## Run records

Wall and thread CPU times, calls, checksums and launch slots are in
each `samples.csv`. The adjacent `counts.csv` gives two 1,000-call
processes per build and case. Across the original releases and the
applicable controls, every process used 0 allocations for empty,
1 (640 bytes) for 16 unlabelled rows and 33 (1,232 bytes) for 16
labelled rows, with equal frees and zero reallocations.

| Series | Samples, counts and summaries | Revisions, hashes and load |
|---|---|---|
| P1 | [Release writes](results/storage-100) | [Builds](results/provenance.json) |
| P2 | [Release writes](series-2/results/storage-100) | [Builds](series-2/results/provenance.json) |
| P3 | [Release writes](series-3/results/storage-100) | [Builds](series-3/results/provenance.json) |
| L1 | [Four orders](orders) | [Relinks](orders/provenance.json) |
| L2 | [Four orders](repeat/orders) | [Relinks](repeat/orders/provenance.json) |
| Regression controls | [Take and reads](regressions/results/storage-18), [callbacks](regressions/results/callbacks-18) | [Builds](regressions/results/provenance.json) |

Pinned to CPU 3 on a shared i7-7700K on 28 December 2026. CPU 7 is
its sibling. Both threads were under 9% busy over five seconds before
each invocation, with no compiler or Cargo processes detected at launch.
The four orders ran sequentially in each invocation. Builds finished
before measurements. Busy time excludes idle and I/O wait. Each
interval includes the separate memory and count checks. The host had
other work and low off-CPU time alone cannot establish quiet execution.

| Group | UTC | CPU 3 % | CPU 7 % | Load before (1, 5, 15 min) | Load after |
|---|---|---:|---:|---|---|
| P1 | 08:38:46–08:40:00 | 100.00 | 4.82 | 2.22, 3.76, 3.87 | 2.68, 3.57, 3.80 |
| P2 | 08:40:05–08:41:20 | 100.00 | 4.56 | 2.54, 3.53, 3.78 | 3.16, 3.45, 3.73 |
| P3 | 08:41:32–08:42:46 | 100.00 | 6.19 | 2.90, 3.39, 3.71 | 2.90, 3.27, 3.64 |
| L1 32-48 | 08:42:51–08:43:06 | 100.00 | 2.37 | 2.90, 3.27, 3.64 | 2.86, 3.23, 3.62 |
| L1 32-32 | 08:43:06–08:43:20 | 100.00 | 1.59 | 2.86, 3.23, 3.62 | 2.74, 3.19, 3.60 |
| L1 48-48 | 08:43:20–08:43:36 | 100.00 | 7.21 | 2.74, 3.19, 3.60 | 3.03, 3.23, 3.61 |
| L1 48-32 | 08:43:36–08:43:51 | 100.00 | 3.77 | 3.03, 3.23, 3.61 | 2.96, 3.20, 3.59 |
| L2 32-48 | 08:43:56–08:44:11 | 100.00 | 6.33 | 2.81, 3.17, 3.58 | 2.93, 3.17, 3.57 |
| L2 32-32 | 08:44:11–08:44:26 | 100.00 | 6.64 | 2.93, 3.17, 3.57 | 2.88, 3.15, 3.56 |
| L2 48-48 | 08:44:26–08:44:42 | 100.00 | 6.76 | 2.88, 3.15, 3.56 | 3.04, 3.17, 3.56 |
| L2 48-32 | 08:44:42–08:44:57 | 100.00 | 7.09 | 3.04, 3.17, 3.56 | 3.09, 3.18, 3.55 |
| storage-18 | 08:45:02–08:45:33 | 100.00 | 3.69 | 3.17, 3.20, 3.56 | 2.99, 3.16, 3.53 |
| callbacks-18 | 08:45:33–08:45:46 | 100.00 | 3.83 | 2.99, 3.16, 3.53 | 3.19, 3.20, 3.54 |

## Reproduce

From the repository root with both pins in Git, check the earlier
measurements and replay every archived window here.

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/repeat.py"
python3 -B "$bench/puts/series.py"
testdir="$bench/puts/placement"
python3 -B "$testdir/placement.py"
```

For fresh samples use the [shipped requirements](../../README.md#build-and-verification)
and GNU ld.bfd. This placement experiment depends on the symbol names
and instruction layout of the recorded Ubuntu x86-64 build. It checks
the actual addresses and rejects different offsets. Compiler or linker
changes can invalidate the comparison.

```sh
out=$(mktemp -d)
export CARGO_BUILD_JOBS=3
python3 -B "$testdir/placement.py" build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
# Check both hardware threads for activity and wait for builds to finish
# before each invocation. Reuse the same directory throughout.
python3 -B "$testdir/placement.py" puts "$out" --cpu "$cpu"
python3 -B "$testdir/placement.py" puts "$out" --cpu "$cpu"
python3 -B "$testdir/placement.py" puts "$out" --cpu "$cpu"
python3 -B "$testdir/placement.py" orders "$out"
python3 -B "$testdir/placement.py" orders "$out"
python3 -B "$testdir/placement.py" regressions "$out"
python3 -B "$testdir/placement.py" replay "$out"
```

Omit `--offline` if needed. The builder uses clean Git archives and
the shipped lock snapshots. Rust and Cargo 1.93.1 (Ubuntu package),
LLVM 21.1.8, GCC 15.2, GNU ld 2.46 and glibc 2.43 were used on both
sides. Default features, release opt-level 3 for both library and
generator, three jobs and `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`
match the [earlier run](../README.md). Local build paths can affect
hashes. To inspect the release code, repeat for each side.

```sh
for side in legacy develop; do
    objdump -d --disassemble=run "$out/storage/$side/time"
    lib="$out/storage/$side/libperftest_c.so"
    nm -SC "$lib" | grep storage_put_slice
    nm "$lib" | awk '/storage_put_slice(17h.*E)?$/ {print $3}' |
        while read -r name; do objdump -dw --disassemble="$name" "$lib"; done
done
```

### Ownership and tests

The shipped builder compares each generated Rust file and header with
its pin, checks the direct cast and slice construction, runs C ASan and
UBSan with leak detection against the release Rust libraries, then
runs Valgrind separately. Storage clients balanced 487 and 467
allocations and frees with zero errors. The Rust libraries were
uninstrumented. The [extra check](mixed.c) exercises absent, empty
and nonempty labels, replacement, ordered readback after input release,
null empty clearing and a retained batch after storage destruction.
Valgrind reported 153 allocations and 153 frees with no errors.

```sh
src="$out/callbacks/develop/source"
cp "$out/callbacks/develop/bindings.h" "$out/labelled.h"
for mode in san plain; do
    flags=
    if [ "$mode" = san ]; then flags="-fsanitize=address,undefined -fno-omit-frame-pointer"; fi
    cc -std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror $flags "$testdir/mixed.c" \
        -I"$src/examples/perftest-c/c" -I"$out" -L"$out/storage/develop" \
        -lperftest_c -Wl,-rpath,'$ORIGIN/storage/develop' -o "$out/$mode"
done
ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1 "$out/san"
valgrind --leak-check=full --show-leak-kinds=all --errors-for-leak-kinds=all \
    --error-exitcode=9 "$out/plain"
(
    cd "$src"
    cargo test --locked --offline --lib -p prebindgen-c -p perftest-c
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p prebindgen-c
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c labelled
)
```

All 163 enabled generator tests passed in both profiles (one ignored).
All 25 debug client tests and the four release tests matching
`labelled` passed. The full release client suite on unmodified
develop had **one unrelated failure** in 25 tests. Removing the
`labelled` filter reproduces the [static byte-view assertion](../../../../perftest-c/src/conversion_allocations.rs#L815-L818).
The two pointers for a byte literal differed, also when the test ran
alone. The test binary contains two copies of `original bytes` at file
offsets 0xe3bb3 and 0xe4e60 (check with `grep -abo "original bytes"` on
the release test executable). This test does not call storage. No shared
or JNI code changed.

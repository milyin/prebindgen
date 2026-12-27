# Does the 16-row slowdown follow the C callback?

[Issue 1157](https://github.com/milyin/prebindgen/issues/1157) follows the
[lower-noise recheck](../recheck/README.md). A is
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [develop](https://github.com/milyin/prebindgen/tree/e5a86a8d067db5a3644f2cb1c0eb6865cff29796).
Only JNI benchmark files changed on develop since the recheck's measured
revision. The original C driver and both earlier sets of samples are unchanged.

**The slowdown follows callback placement on this host.** The unchanged
unlabelled batch was 13.39% slower on the first run and 13.72% slower
on the quieter repeat. In the repeat the C function-pointer call
reproduced the loss without Rust dispatch
(+22.49%). Matching the callback offsets left no resolved loss in either
path. Swapping the offsets made the retained batch 18.49% faster. Both
orders agreed on the loss in direct C and on the reversal. The retained
length check never showed a repeatable slowdown.

**Keep the original workload as the release check.** Matching at offset
zero places both callbacks at the slower of the two observed offsets for
unlabelled rows. It gives no evidence that forcing alignment would speed
up develop. These measurements do not justify a generated-code change.
The direct caller uses different argument registers and stack-resident
rows, and omits the retained path. A smaller dispatch difference, other
layout effects and the specific hardware mechanism remain open. The
experiments compare ABIs within a placement. They do not measure the cost
of individual stages or establish equivalence when a change is unresolved.

## Results

A and B are median wall ns per call. Wall and thread CPU changes are paired
by round. ABBA and BAAB split wall changes by launch order. Agree counts
rounds in the median wall direction out of 16. The threshold is each row's
same-build p90. A result marked unresolved can still hide a difference.

### First run on CPU 3

The original unlabelled loss cleared the threshold narrowly. Activity on
the sibling rose during the controls. Direct C calls were slower in all
16 unlabelled rounds but the median fell just below the threshold
(+22.14% versus 22.27%). None of the diagnostics cleared both criteria
in this run, including the apparent reversal when the offsets were swapped.

| Dispatch | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | p90 | Agree | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.475 | 4.577 | +1.92% | +2.39% | +1.60% | +1.92% | 5.80% | 14 | Unresolved |
| Item | Present | 5.496 | 5.244 | -4.67% | -2.41% | -5.38% | -4.67% | 9.95% | 14 | Unresolved |
| Batch | Absent | 18.541 | 21.012 | +13.39% | +13.39% | +14.23% | +13.37% | 12.76% | 15 | Slower |
| Batch | Present | 29.131 | 25.781 | -11.55% | -11.96% | -11.40% | -11.56% | 1.78% | 16 | Faster |
| Length | Absent | 3.858 | 3.627 | -7.11% | -7.66% | -5.79% | -7.10% | 26.98% | 13 | Unresolved |
| Length | Present | 3.950 | 3.812 | -5.81% | -3.49% | -8.06% | -5.80% | 41.82% | 11 | Unresolved |
| Direct | Absent | 17.149 | 20.621 | +22.14% | +22.78% | +20.35% | +22.12% | 22.27% | 16 | Unresolved |
| Direct | Present | 28.218 | 25.727 | -10.07% | -20.99% | -9.03% | -10.07% | 35.83% | 16 | Unresolved |
| Aligned batch | Absent | 23.105 | 23.789 | -0.10% | +1.78% | -0.76% | -0.09% | 28.37% | 9 | Unresolved |
| Aligned batch | Present | 29.608 | 28.059 | -1.40% | -1.72% | -1.40% | -1.40% | 30.24% | 11 | Unresolved |
| Aligned direct | Absent | 20.571 | 20.453 | -1.12% | -1.59% | -1.11% | -1.12% | 38.15% | 12 | Unresolved |
| Aligned direct | Present | 25.141 | 24.543 | -1.30% | -3.15% | -0.08% | -1.29% | 16.15% | 13 | Unresolved |
| Swapped batch | Absent | 22.330 | 18.254 | -18.83% | -19.66% | -17.49% | -18.84% | 45.43% | 15 | Unresolved |
| Swapped batch | Present | 27.644 | 29.838 | +6.51% | +9.11% | +6.11% | +6.51% | 40.24% | 12 | Unresolved |

### Frozen repeat on CPU 0

Direct C at the original offsets now clears both thresholds. At equal
offsets the paired changes were -1.95% for retained dispatch and +0.13%
for direct C, below p90 values of 2.42% and 11.25%. The absent-label length
check had only 13 agreeing rounds. With labels present the length check
and direct C were faster, and neither matched pair resolved a change.
The labelled row loop calls different library functions, so the
unlabelled finding alone cannot explain the labelled results.

| Dispatch | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | p90 | Agree | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.475 | 4.568 | +2.34% | +1.82% | +4.02% | +2.35% | 9.04% | 13 | Unresolved |
| Item | Present | 5.513 | 5.266 | -4.66% | -4.49% | -4.75% | -4.66% | 16.78% | 12 | Unresolved |
| Batch | Absent | 18.517 | 21.046 | +13.72% | +13.26% | +14.53% | +13.72% | 6.00% | 16 | Slower |
| Batch | Present | 29.243 | 25.862 | -11.98% | -11.65% | -12.11% | -11.98% | 7.28% | 16 | Faster |
| Length | Absent | 3.657 | 3.421 | -5.97% | -5.81% | -6.22% | -6.18% | 5.30% | 13 | Unresolved |
| Length | Present | 3.651 | 3.417 | -6.36% | -6.22% | -6.42% | -6.36% | 1.24% | 16 | Faster |
| Direct | Absent | 16.173 | 19.805 | +22.49% | +22.63% | +22.36% | +22.49% | 0.99% | 16 | Slower |
| Direct | Present | 26.618 | 23.900 | -9.98% | -9.98% | -10.12% | -9.99% | 1.91% | 16 | Faster |
| Aligned batch | Absent | 21.919 | 21.489 | -1.95% | -1.86% | -2.17% | -1.95% | 2.42% | 15 | Unresolved |
| Aligned batch | Present | 26.753 | 25.883 | -2.83% | -2.10% | -3.25% | -2.83% | 5.44% | 13 | Unresolved |
| Aligned direct | Absent | 19.865 | 19.880 | +0.13% | +0.38% | -0.14% | +0.37% | 11.25% | 8 | Unresolved |
| Aligned direct | Present | 24.172 | 23.991 | -0.75% | -0.05% | -0.94% | -0.72% | 6.15% | 10 | Unresolved |
| Swapped batch | Absent | 22.095 | 17.939 | -18.49% | -18.18% | -19.31% | -18.50% | 5.30% | 16 | Faster |
| Swapped batch | Present | 26.697 | 28.642 | +7.47% | +8.20% | +6.38% | +7.05% | 16.83% | 15 | Unresolved |

## What the controls exercise

The release comparison uses the [original driver](../dispatch.c) and all four
of its cases. The aligned and swapped series compile the same driver with
[one extra declaration](../placement.h) that puts `batch` in a separate text
section. Padding before the function selects its offset modulo 64. Each series
uses the same two Rust libraries.

The [diagnostic patch](../controls.patch) applies only to a scratch copy.
It keeps the row callback, both clocks, warmup, allocator probe and checks
from the driver.

* **Length** retains the batch handler and calls through the shipped Rust
  dispatch. The callback checks a non-null loan of length 16, adds the length
  to the checksum and counts one delivery. It reads no row or label.
* **Direct** calls the original `batch` through a C function pointer with the
  corresponding ABI. C owns the same 16 seed records and keeps them and
  their labels live until all calls finish. No storage or Rust handler is
  involved. Present labels still call the library's string length function.
  The pointer is loaded once per window from a volatile object. The first
  pair reproduces the original offsets, the second matches them at zero.

Each process checks one delivery per call and one context drop at teardown.
The retained handler invokes the drop hook. In the direct case C releases
its rows and invokes the hook itself. No borrowed pointer escapes. Per-call
sums are 7 and 20 for items, 2312 and 4080 for row loops (absent and present),
and 16 for both length checks. Seeding, registration, verification and drops
stay outside timing and counting.

### Linked code

These are ELF symbol values in the timing executables. Page relocation
preserves the low bits. The two numbers in each pair are A and B.

| Series | Batch addresses | Offsets mod 64 | Other measured functions |
|---|---|---|---|
| [Original](original/samples.csv) | 0x1d30 / 0x1d40 | 48 / 0 | item 0x1da0 / 0x1db0 |
| [Controls](controls/samples.csv) | 0x20f0 / 0x20c0 | 48 / 0 | length 0x1f30 on both, direct caller 0x1810 on both |
| [Aligned](aligned/samples.csv) | 0x1f00 / 0x1f00 | 0 / 0 | retained |
| [Direct aligned](direct-aligned/samples.csv) | 0x20c0 / 0x20c0 | 0 / 0 | direct caller 0x1810 on both |
| [Swapped](swapped/samples.csv) | 0x1f00 / 0x1f30 | 0 / 48 | retained |

In the direct pair, matching moves only A's callback and leaves the B
executables byte-identical. In the retained pair, going from matched to
swapped moves B's callback and leaves the A executables byte-identical.
The original driver uses the compiler's default layout. Moving its batch
to the separate section can also reposition other functions.

All ten optimized executables have the same 34 bytes from `batch+0x3e`
through the loop back edge at `batch+0x5e`. The absent-label path advances
40 bytes, tests the label, multiplies and accumulates. The taken label
branch calls `string_len` or `labelled_string_len`. Entry registers differ.
In both direct pairs the loop still contains an indirect call at 0x1841
through r13 on A and at 0x184f through r12 on B. The length callback
tests the pointer, compares against 16 and updates the two counters with
a packed add and store. Calls to the exported batch dispatch remain in
both original and control executables.

## Checks on 27 December 2026

Both pairs of generated headers and Rust bindings matched their Git
snapshots byte for byte. The release builds used the recheck locks, Rust
1.101.0, optimization level 3 for both generator and library, and GCC
15.2 with `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`. A adds
`-DLEGACY`. The placement builds add `-include placement.h` and
`-DOFFSET=N` using the decimal offsets above. Count builds add `-DCOUNT`
and link the [counter](../../counter.c) separately from the timing builds.
Every process verifies the loaded library. The sampler checks executable and
library hashes again after measurement.

All 112 separate count samples across both runs recorded zero allocations,
reallocations, requested bytes and frees. The owned string probe succeeded
in each count process. Separate Valgrind runs over all ten timing executables
reported zero errors and zero live bytes. With setup and teardown included,
the original, aligned and swapped executables balanced 89 allocations and
frees on A and 85 on B. Both direct pairs ran the extended smoke cases
and balanced 195 on A and 189 on B.

The shared i7-7700K allowed logical CPUs 0–7. Over ten seconds before
the controls were built, CPU 3 and sibling 7 were 2.91% and 4.12% busy,
the quietest pair by combined Linux tick deltas excluding idle and I/O
wait. The first run used CPU 3. In a 60-second interval during
the original series, CPU 3 was 100% busy and CPU 7 was 1.28% busy.

Over 120 seconds spanning the controls and aligned runs, CPU 7 averaged
18.80% busy. This prompted one full repeat on the frozen binaries. CPU 0
and sibling 4 were the quietest pair over a fresh ten seconds (1.81% and
3.33%). The repeat ran on CPU 0, with diagnostics first and the original
workload last. CPU 4 was 0.93% busy over 60 seconds during the repeat
controls, 3.34% over a later 115 seconds and 3.36% over 60 seconds
during the final workload. A monitor pinned
to CPU 1 sampled process names once a second. It observed C compilation
during preparation and no compilers during sampling.
See the [second set of samples](repeat) and [load records](repeat/provenance.json). Each run stands on its own.

## Sampling and replay

[isolate.py](../isolate.py) uses the [storage sampler](../../run.py)
and the [same decision rule](../recheck/README.md#how-to-read-the-measurements)
independently for each row. After 100 warmup calls, double until at least
50 ms wall time, then measure twice that many calls. Each series shuffles
cases in each of 16 rounds, alternating ABBA and BAAB. Compare the two
means of wall ns per call within each round as `100 × (B / A − 1)`.
Require at least 14 rounds in the median direction and a median magnitude
above the inclusive p90 of 32 same-build differences
(`100 × |second / first − 1|`). Thread CPU is diagnostic. Each directory
contains raw wall and thread CPU times, separate counts and a recomputable
summary. [Provenance](provenance.json) records revisions, release profiles,
toolchains, flags, hashes, symbols, UTC times and Linux load averages.

Replay from the repository root without a build. The last command checks
both runs' grids, orders, checksums, timings, summary decisions, zero counts,
fixture and binding hashes, shared library identities and placement. It
prints the paired wall and CPU changes and splits wall time by order.

```sh
cb=examples/bench-c-collections/storage/callbacks
python3 -B "$cb/compare.py"
python3 -B "$cb/repeat.py"
python3 -B "$cb/recheck.py"
python3 -B "$cb/isolate.py"
python3 -B "$cb/resample.py"
```

For a fresh run use the [recheck prerequisites](../README.md#reproduce),
GNU patch and binutils on x86-64 Linux. The code checks assume GCC's
observed instruction patterns and different offsets in the original pair.
Inspect the disassembly again if the toolchain changes. Choose a quiet
allowed CPU and check its sibling. The first command that builds the
libraries also runs the standard 18 ms comparison on CPU 5. Only the
subsequent 100 ms series enter this comparison. The script builds
every variant before collecting the first of those series. [resample.py](../resample.py)
checks those hashes and reuses the same binaries.

```sh
cb=examples/bench-c-collections/storage/callbacks
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
out=$(mktemp -d)
old=5e149f869710dfb71162c5af854c20e3ccb44cef
rev=e5a86a8d067db5a3644f2cb1c0eb6865cff29796
CARGO_BUILD_JOBS=3 python3 -B "$cb/compare.py" "$out" --cpu 5 --develop "$rev" --offline
git show "$old:examples/perftest-c/include/perftest.h" | cmp - "$out/legacy/bindings.h"
git show "$old:examples/perftest-c/generated/perftest.rs" | cmp - "$out/legacy/bindings.rs"
for ext in h rs
do
    git show "$rev:examples/perftest-c/generated/labelled.$ext" | cmp - "$out/develop/bindings.$ext"
done
python3 -B -u "$cb/isolate.py" "$out" --cpu 3
python3 -B -u "$cb/resample.py" "$out" --cpu 0
```

Inspect the linked code and repeat the separate memory checks. The loop
digest command uses GNU objdump and xxd. On these builds all ten digests
were `55c45995176676b7bd91d79bd0bd7c5158e0a1a799e2a866009c76b6b6d8ce4e`.

```sh
for kind in time count
do
    cmp "$out/isolation/controls/develop/$kind" "$out/isolation/direct-aligned/develop/$kind"
    cmp "$out/isolation/aligned/legacy/$kind" "$out/isolation/swapped/legacy/$kind"
done
for exe in "$out"/isolation/*/*/time
do
    valgrind --leak-check=full --error-exitcode=9 "$exe"
    objdump -dw --disassemble=batch "$exe"
    objdump -dw --disassemble=batch "$exe" |
        sed -n '/\$0x28,/,/jne.*batch+0x3e/p' | cut -f2 | xxd -r -p | sha256sum
    objdump -dw --disassemble=direct "$exe"
    objdump -dw --disassemble=length "$exe"
    objdump -dw "$exe" | grep 'call.*storage_callback_vec'
done
```

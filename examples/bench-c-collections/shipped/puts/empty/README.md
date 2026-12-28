# Empty C slice writes at matched storage offsets

C clients can clear storage with `storage_put_slice(s, NULL, 0)` in
0.5.1 and `labelled_storage_put_slice(s, (labelled_payload_slice_view){NULL, 0})`
on develop. The earlier timer always supplied a live array of length
zero. Here both forms took about 0.2 ns longer on develop even with
empty storage and matching Rust function positions.

**The slower median persisted. No comparison cleared the rule in both
series.** These are measurements of the whole call on one shared host.
They leave the size and cause of any loss unresolved.

- **Normal links.** The array case took 2.83% and 2.74% longer.
  Neither cleared noise. The null case took 2.83% and 2.71% longer.
  Only the first cleared noise.
- **Equal offsets.** Both forms were slower by 0.20–0.28 ns across
  positions 32 and 48. Both launch orders agreed in every comparison.
  All four passed the slowdown rule in series 1 and none in series 2.
  At 32 the null case lost all 16 rounds twice, but the second change
  of +2.97% was below a same-build p90 of 10.29%.
- **16 unlabelled rows.** Neither release control cleared the rule.
  The second lost all 16 rounds, +4.81% against 4.86% noise.
  These repeats leave the [earlier loss](../placement/README.md)
  open. They do not establish parity.

## What the timer includes

The [unchanged driver](../../driver.c) passes the embedded array even at
length zero. Its label switch has no effect then, so we use only the
flag-off case. The **array** series also keeps the original unlabelled
16-row replacement on the normal link as a positive control.

The [diagnostic](empty.py) copies the same source into the build directory
and inserts one case before the normal put loop. This matches the
[shipped clear](../../../../perftest-c/c/retained_labelled.h#L66-L72)
on develop. The case selection happens once per run, outside the loop.

```c
if (!c->n) {
    for (uint64_t i = 0; i < calls; ++i) put(c->s, NULL, 0);
    break;
}
```

Both callers seed empty storage outside timing, warm up with 100 calls,
double the call count until a pass lasts at least 50 ms, then time twice
that many calls. Each process checks the loaded library, checksum and
final state. The count clients separately repeat 1,000 calls twice per
build and case. All empty writes had **zero allocations, reallocations,
bytes and frees**. The 16-row control allocated 640 bytes once and freed
one block per call, with no reallocations.

[The separate check](clear.c) fills storage with 16 labelled rows,
checks the first row, clears it and checks absence through both get APIs.
It clears again, checks absence again, then reuses the storage and checks
ordered readback and independent ownership after input release. With
either pointer on either ABI the first clear freed **33 blocks** (the
vector, 16 boxes and 16 string buffers) without allocating. The timing
results cannot predict the cost of dropping a populated batch.

## Reading the results

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [the placement study's develop pin](https://github.com/milyin/prebindgen/commit/0e75640ca82dc30f20fcb882d5326319ac417ac7).
Only benchmark files changed between B and the
[task base](https://github.com/milyin/prebindgen/commit/9d00cf3a746f0caf33ff156203759910f2f48580).

Each row links to the raw wall and thread CPU times, call counts, checksums,
allocation counts and summary. A and B show median wall ns per call
across 32 launches each. For each of 16 rounds, average the two launches
per build in ns per call. Δ is the median paired difference B − A. The
paired percentage is the median of 100 × (B/A − 1) with inclusive
quartiles. The two order columns split it into eight rounds each. CPU
uses the same pairing on thread CPU time.

Apply the [wall-time rule](../../README.md#timing-protocol) independently
to each row. At least 14 rounds must agree with the median's sign and
its magnitude must exceed the inclusive p90 of 32 same-build differences,
100 × |second / first − 1|. A positive value means develop took longer.
A “no” leaves the comparison unresolved. No pooling across series,
pointers or links.

Use the **directory name** to identify the pointer form. For example,
`1-32-array-0` means series 1, equal offset 32, live array and no rows.
In the shared sampler's `summary.json`, the suffix `null` refers to
the absent **label** in both forms.

| Case | Series | A ns | B ns | Δ ns | Paired % [Q1, Q3] | ABBA % | BAAB % | Agree | p90 % | CPU % | Clears rule |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| [release array](results/1-release-array-0) | 1 | 8.01 | 8.25 | +0.23 | +2.83 [+1.75, +3.19] | +3.27 | +1.34 | 13 | 9.30 | +2.85 | no |
| [release array](results/2-release-array-0) | 2 | 8.07 | 8.31 | +0.22 | +2.74 [+2.34, +2.97] | +2.82 | +2.47 | 15 | 3.38 | +2.75 | no |
| [release null](results/1-release-null-0) | 1 | 8.02 | 8.25 | +0.23 | +2.83 [+2.61, +3.04] | +2.96 | +2.73 | 16 | 1.92 | +2.84 | yes |
| [release null](results/2-release-null-0) | 2 | 8.04 | 8.26 | +0.22 | +2.71 [+2.14, +3.31] | +3.19 | +2.59 | 14 | 3.63 | +2.71 | no |
| [32 array](results/1-32-array-0) | 1 | 8.03 | 8.25 | +0.20 | +2.53 [+2.44, +3.03] | +2.69 | +2.49 | 15 | 1.70 | +2.66 | yes |
| [32 array](results/2-32-array-0) | 2 | 8.14 | 8.33 | +0.20 | +2.46 [+0.49, +3.93] | +1.12 | +3.42 | 13 | 16.15 | +2.44 | no |
| [32 null](results/1-32-null-0) | 1 | 8.00 | 8.25 | +0.23 | +2.87 [+2.65, +3.34] | +2.96 | +2.87 | 16 | 1.52 | +2.90 | yes |
| [32 null](results/2-32-null-0) | 2 | 8.04 | 8.29 | +0.24 | +2.97 [+2.52, +3.48] | +3.08 | +2.97 | 16 | 10.29 | +2.97 | no |
| [48 array](results/1-48-array-0) | 1 | 8.01 | 8.24 | +0.24 | +3.00 [+2.44, +3.14] | +2.54 | +3.01 | 16 | 1.20 | +2.93 | yes |
| [48 array](results/2-48-array-0) | 2 | 8.19 | 8.36 | +0.21 | +2.58 [-2.01, +3.62] | +3.12 | +1.40 | 11 | 6.15 | +2.57 | no |
| [48 null](results/1-48-null-0) | 1 | 8.02 | 8.27 | +0.25 | +3.16 [+2.61, +3.84] | +3.11 | +3.16 | 15 | 2.43 | +3.11 | yes |
| [48 null](results/2-48-null-0) | 2 | 8.13 | 8.35 | +0.28 | +3.42 [+1.78, +4.79] | +3.42 | +3.55 | 13 | 5.94 | +3.42 | no |
| [release 16 rows](results/1-release-array-16) | 1 | 51.44 | 53.36 | +1.22 | +2.32 [-0.72, +4.51] | +3.09 | +2.23 | 11 | 9.29 | +2.33 | no |
| [release 16 rows](results/2-release-array-16) | 2 | 50.77 | 53.21 | +2.44 | +4.81 [+4.22, +5.26] | +4.51 | +5.03 | 16 | 4.86 | +4.85 | no |

## Linked code

The [placement builder](../placement/link.py) relinks the same object
files for each ABI. The ordinary relink reproduced its own clean release
byte for byte. Swapping the order of the Rust function and an unrelated
function moved the Rust entry 16 bytes while keeping each diagnostic
wrapper fixed. The release wrapper is elsewhere. Offsets below are
relative to the start of the library, with the position modulo 64
in parentheses.

| Link | A wrapper | A storage | B wrapper | B storage |
|---|---:|---:|---:|---:|
| Release | 0x9d60 | 0xa320 (32) | 0x4e4d0 | 0x62bf0 (48) |
| 32 | 0x9fc0 | 0x5060 (32) | 0x4e730 | 0x14060 (32) |
| 48 | 0x9fc0 | 0x5070 (48) | 0x4e730 | 0x14070 (48) |

- **C callers.** The handle, data and length travel in RDI, RSI and
  RDX. The release loops load the length and use LEA for the embedded
  array on A or copy the pointer from R13 on B. The indirect calls are
  at 0x24d3 and 0x2231. Both null loops load the handle and zero ESI
  and EDX with XOR on every iteration, in opposite orders. Their calls
  are at 0x25ec and 0x22db. Each loop has a counter increment, compare
  and backward branch. The clients are identical across links within
  each ABI and pointer form.
- **Wrappers.** A checks the handle, tests the pointer and conditionally
  selects a zero length and address 8 for null. B uses OR on length
  and pointer, selects address 8 when both are zero, and saves and
  restores RBX, R14 and R15. The success paths through RET measured
  39 and 40 bytes. Within each ABI the bytes matched across links
  after masking the indirect call displacement. The relative relocations
  at 0x55988 on A and 0xd8778 on B point to the respective storage
  entries above.
- **Rust storage.** The six 604-byte functions match the
  [previous study](../placement/README.md#what-executes) after masking
  only RIP-relative and direct call displacements. The branch at +0x1b
  jumps to +0x137 for length zero, bypassing allocation and cloning.
  Old length zero skips label drops at +0x177. Old capacity zero skips
  deallocation at +0x1cf. The function still installs the empty vector.

Matching storage offsets leaves different callers, wrapper code,
addresses and branch targets. Comparing null with array also changes
the C loop. These controls cannot isolate a wrapper cost or identify
a processor mechanism. No production code, alignment or original
benchmark source was changed.

## Build and host checks

[Provenance](results/provenance.json) records pins, locks, commands,
tool versions, source and binary SHA-256 hashes, addresses, memory
checks, raw CSV hashes and per-window load and ticks. These fresh library
hashes differ from the earlier study's. The address and normalized
code checks above passed. The time and count executables and libraries
were checked against their frozen hashes before and after each window.

Both generated Rust and header snapshots matched their pins. GCC 15.2
used `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror` against the
uninstrumented Rust 1.93.1 release libraries with LLVM 21.1.8, GNU ld
2.46 and glibc 2.43. C ASan and UBSan with leak detection passed.
Separate Valgrind 3.26 checks reported zero errors and balanced allocation
and free totals of 487 and 467 for A and B on each timed client, and
829 and 805 on the expanded clear check.

The two sequential series ran on CPU 3 of a shared i7-7700K on
28 December 2026. Each window started after five seconds with both
CPU 3 and sibling CPU 7 under 10% busy and a process check for
compilers, Cargo and Java. The [host sampler](results/host.csv) on
CPU 2 saw no JVM or compiler activity in 221 samples about two seconds
apart. It also tracks CPUs 4 and 0 used by the separate Kotlin study.
The CPU 3 and 7 numbers below come from the per-window ticks in
provenance. Busy excludes idle and I/O wait. Load averages are for
one, five and fifteen minutes.

The launch check does not guarantee a quiet window. Sibling activity
reached 12.39% during the second offset-32 array case, which also had
the highest repeat noise (16.15%). Thread time followed wall time
closely, but that cannot exclude contention. All windows and rounds
are included. Each interval includes the separate memory and count
checks.

| Series, case | UTC | CPU 3 % | CPU 7 % | Load before | Load after |
|---|---|---:|---:|---|---|
| 1-release-array-0 | 10:07:13–10:07:32 | 100.00 | 0.54 | 0.91, 1.53, 2.08 | 1.07, 1.53, 2.07 |
| 1-release-null-0 | 10:07:47–10:08:06 | 100.00 | 0.60 | 1.22, 1.53, 2.06 | 1.22, 1.51, 2.04 |
| 1-32-array-0 | 10:08:11–10:08:29 | 100.00 | 1.13 | 1.12, 1.49, 2.03 | 1.15, 1.47, 2.01 |
| 1-32-null-0 | 10:08:34–10:08:53 | 100.00 | 1.45 | 1.22, 1.48, 2.01 | 1.17, 1.46, 2.00 |
| 1-48-array-0 | 10:08:58–10:09:17 | 100.00 | 0.70 | 1.07, 1.43, 1.98 | 1.11, 1.42, 1.97 |
| 1-48-null-0 | 10:09:22–10:09:40 | 100.00 | 1.35 | 1.19, 1.43, 1.97 | 1.35, 1.45, 1.96 |
| 1-release-array-16 | 10:09:45–10:10:01 | 100.00 | 3.09 | 1.24, 1.43, 1.95 | 1.72, 1.52, 1.98 |
| 2-release-array-0 | 10:10:06–10:10:24 | 100.00 | 4.37 | 1.66, 1.51, 1.97 | 1.62, 1.51, 1.96 |
| 2-release-null-0 | 10:10:55–10:11:13 | 100.00 | 2.09 | 1.33, 1.45, 1.92 | 1.33, 1.44, 1.91 |
| 2-32-array-0 | 10:11:18–10:11:37 | 100.00 | 12.39 | 1.30, 1.43, 1.91 | 1.75, 1.52, 1.93 |
| 2-32-null-0 | 10:11:42–10:12:01 | 100.00 | 6.14 | 1.61, 1.50, 1.92 | 1.94, 1.59, 1.94 |
| 2-48-array-0 | 10:12:57–10:13:15 | 100.00 | 6.28 | 1.50, 1.51, 1.89 | 1.51, 1.51, 1.88 |
| 2-48-null-0 | 10:13:30–10:13:49 | 100.00 | 4.16 | 1.46, 1.50, 1.87 | 1.55, 1.52, 1.87 |
| 2-release-array-16 | 10:13:54–10:14:10 | 100.00 | 2.05 | 1.42, 1.49, 1.86 | 1.48, 1.50, 1.86 |

## Reproduce

From the repository root, replay the earlier studies and this archive.
The two pinned commits must be available locally.

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/repeat.py"
python3 -B "$bench/puts/series.py"
python3 -B "$bench/puts/placement/placement.py"
python3 -B "$bench/puts/empty/empty.py"
```

For fresh samples use the [placement prerequisites](../placement/README.md#reproduce).
The layout checks require the recorded x86-64 Linux toolchain and reject
changes in linked function addresses or normalized storage instructions.
Local build paths can affect file hashes. The builder extracts both pins
into a new directory, applies the same Cargo locks, uses default features
and builds both libraries and generators at release opt-level 3. Omit
`--offline` if dependencies are not cached.

```sh
out=$(mktemp -d)
export CARGO_BUILD_JOBS=3
python3 -B "$bench/puts/placement/placement.py" build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
study="$bench/puts/empty/empty.py"
python3 -B "$study" prepare "$out" --cpu 3
# Reserve a quiet period separate from other benchmarks.
(
    taskset -c 2 bash examples/bench-jni-storage/layout/isolation/load.sh > "$out/results/host.csv" &
    monitor=$!
    trap 'kill "$monitor"' EXIT
    python3 -B "$study" sample "$out"
)
python3 -B "$study" replay "$out"
```

Inspect the exact changes to the caller and the linked instructions.

```sh
diff -u "$bench/driver.c" "$out/null.c" || test "$?" -eq 1
for side in legacy develop; do
    for view in array null; do
        objdump -dw --disassemble=run "$out/clients/$side/release/$view/time"
    done
    for link in release 32 48; do
        lib="$out/clients/$side/$link/array/libperftest_c.so"
        readelf -rW "$lib" | grep -E "^(0+55988|0+d8778) "
        nm -SC "$lib" | grep storage_put_slice
        nm "$lib" | awk '/storage_put_slice(17h.*E)?$/ {print $3}' |
            while read -r name; do objdump -dw --disassemble="$name" "$lib"; done
    done
done
```

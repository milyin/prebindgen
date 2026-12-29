# Reproduce the preallocated extension trial

Run in this directory with Bash, Git history for both releases, Python 3
and GNU objdump. Replaying the saved paths and times needs no debugger
or build. The last three commands check the preceding studies.

```sh
set -eo pipefail
python3 -B audit_extend.py | diff -u tables.md -
python3 -B -m unittest -q test_extend
python3 -B ../first/audit_first.py | diff -u ../first/tables.md -
python3 -B ../fresh/audit_fresh.py | diff -u ../fresh/counts.md -
python3 -B ../audit_inline.py | diff -u ../tables.md -
```

## Builds

Use upstream Rust and Cargo 1.93.1 on x86-64 Linux, LLD 21.1.8 for Rust,
GCC 15.2, binutils 2.46, Python 3.14.9 and Python-enabled GDB 17.1.
Follow the [cache instructions](../../../README.md#reproduce) through
the fetch step. The absolute scratch name was 86 bytes and the cache
name 92. Return here with an unused run directory.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
python3 -B build_extend.py "$ROOT/run"
python3 -B record_extend.py "$ROOT/run"
python3 -B audit_extend.py --paths-only "$ROOT/run/results"
```

[The builder](build_extend.py) creates two temporary Git trees from
[develop](https://github.com/milyin/prebindgen/commit/0752535cc3b7aa77285a70e9485dc65b69980c69).
Inspect them after building with these commands.

```sh
base=0752535cc3b7aa77285a70e9485dc65b69980c69
git diff "$base" facfc6f5d01083e1aea6bd2223d0201643287a7e  # first
git diff "$base" 3f073dc43e334ddfef04d7492e82b8463ba1929f  # extend
```

Only the assignment changes. The first tree uses the exact
[previous map and collect](../first/build_first.py). The second
reserves space once, extends with the same map, then installs the
vector. The [release builder](../builds.py) extracts each clean
archive at the same name within each source length. It uses the
adjusted develop lock on all modern trees and the legacy lock on
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).
Cargo builds perftest-c with `--release --locked --offline --config profile.release.build-override.opt-level=3`.
Both library and generator use opt-level 3. Hashes and code positions
can differ across rebuilds. Check the linked bytes before using these
loop offsets.

## What the counts include

[The recorder](record_extend.py) verifies the loaded library and
runs the [same debugger script](../first/steps.gdb) on the heap
counter's second warmup write, once per label case. The first call
installed 16 matching rows. The [replay](audit_extend.py) disassembles
the recorded bytes at the linked addresses, follows branches, enters
direct calls by address and follows each return. It requires 16
identical clone paths and 16 identical old-row drops in each trace.
Fixed work is everything else inside the Rust writer and its iterator
helpers, including allocation setup, the old vector free, installing
the new vector and returning. The common C entry adds 14 instructions
on success through the first return, including the writer call.

Each indirect call to the allocator shim, allocation, string clone or
deallocation counts once. Their internals are excluded. The separate
heap counters include the string buffers too. They report allocations,
reallocations, requested bytes and frees per replacement over 1,000
calls after warmup. A test for a null allocator result checks success.
The tests inside the label-first loop check label presence, allocation
success for text and the row bound. There is no capacity comparison
or growth call. No counter detected a reallocation.

Stack counts include pushes, pops and memory operands on the stack,
one per instruction. Address calculations and implicit return-address
traffic are excluded. The [previous alias accounting](../first/method.md#counting-the-second-replacement)
still applies. In extend the writer passes its stack pointer at +0x86.
The fold reads state through RDX and RCX at +0x11, +0x14 and +0x3c
and updates the saved length through RAX at +0x10d. Only collect also
writes the returned vector through RBX in from_iter. The tables count
`cmp` and `test` separately from conditional jumps.

## Timings and ownership

Proceed when both fixed and total unlabelled work fall against collect.
The timing comparison uses legacy, unchanged develop and extend.
Collect is a work comparison only.

```sh
python3 -B ../builds.py "$ROOT/run" legacy
python3 -B time_extend.py prepare "$ROOT/run"
python3 -B ../first/check_clients.py "$ROOT/run" --trial extend
python3 -B time_extend.py sample "$ROOT/run" --cpu 3
python3 -B audit_extend.py "$ROOT/run/results"
```

[Preparation](time_extend.py) builds the original [heap](../../heap.c)
and [control](../../../../../../driver.c) clients using
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only for 0.5.1 and
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. Counters add
`-DCOUNT` and counter.c. Separate C clients add
`-fsanitize=address,undefined -fno-omit-frame-pointer` with
`ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`
against release Rust. The loaded library must match the intended
file for every measured launch. [106](results/106/links.json) and
[119](results/119/links.json) record the builds, inputs, client loops,
hashes and debugger traces.

The [sampler](../sample.py) follows the [three-way protocol](../README.md#timing-protocol).
Each of 16 rounds runs legacy, develop and extend then the reverse,
swapping starting order each round. Seed 989 shuffles the two label
cases. Each process warms up for 100 calls, doubles the call count
until reaching 50 ms, then measures twice that count. The 100 ms
target is nominal. CPU 3 and sibling 7 must both be below 10% busy
over five seconds before starting. Whole series at or above 10%
sibling activity are saved and excluded.

Tables show median wall ns per call across launches, the median
percentage change of paired round means with inclusive quartiles,
order splits, agreeing signs, repeat noise, thread CPU change and
off-CPU p90. Repeat noise is the inclusive p90 of 32 absolute changes
from first to second launch within a build. A direction needs at
least 14 agreeing signs and magnitude above repeat noise in each
of two quiet series, with the same direction in both.

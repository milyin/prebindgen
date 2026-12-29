# Reproduce the ID 55 comparison

The [client](../../../../../../reads/reads.c) is unchanged. The two
[loops](../../../../../../reads/method.md#calls-and-controls) seed one
row by take, with ID 55, sequence 5, value 3.5, a true flag and either
a null label or `"hello, payload"` (14 bytes). On success, both add 55
inside timing. The full loop drops every result. The conditional loop
tests the label and skips the drop for null. No batch operation is timed.

## Replay

Run here with Python 3.10 or later, Git and the two release commits available.
The first two commands verify the archive and test the handling of
relocated panic messages. The others replay the
[writer experiment](../README.md) and [earlier reads](../../../../../../reads/README.md).

```sh
set -eo pipefail
python3 -B replay_singles.py | diff -u tables.md -
python3 -B -m unittest test_replay_singles.py
python3 -B ../audit_inline.py | diff -u ../tables.md -
python3 -B ../reads.py | diff -u ../reads.md -
python3 -B ../../../../../../reads/compare_reads.py
```

[Replay](replay_singles.py) checks the source hashes, release profiles,
locks, generated API, linked instructions, artifact hashes across
attempts, launch order, ID sums, counters and activity cutoff. The
[106-byte](results/106/provenance.json) and
[119-byte](results/119/provenance.json) records include host and tool
versions, start and end counters, load, hashes and assembly. In each
numbered directory `samples.csv` records calls, wall and thread CPU
nanoseconds and sum for each process. The separate `counts.csv` gives
allocation calls, reallocations, requested bytes and frees per read.

## Build and run

Use the [in-place setup](../../../README.md#reproduce) through the cache
population step. Use an empty 86-byte absolute `ROOT`, 92-byte cache
name, upstream x86-64 Linux Rust/Cargo 1.93.1 and LLD 21.1.8. Return
here and choose a quiet SMT core. The assembly checks expect the layout
produced with GCC 15.2 and binutils 2.46 on this host.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
python3 -B ../builds.py "$ROOT/run"
python3 -B ../builds.py "$ROOT/run" legacy
python3 -B campaign.py prepare "$ROOT/run"
python3 -B replay_singles.py --prepared "$ROOT/run"
python3 -B campaign.py sample "$ROOT/run" --cpu 3
python3 -B replay_singles.py "$ROOT/run/singles"
```

The `--prepared` check verifies the frozen binaries and linked paths
for both lengths before timing. A fresh link can move the panic
message even on 0.5.1. Replay allows the RIP-relative displacement
of the `lea` into `%rdi` before `panic_fmt` to change at entry +0x8f
on legacy, +0xd2 on develop and +0x337 with the hint. It verifies
the encoded instruction, target and reconstructed listing hash.
The [regression tests](test_replay_singles.py) cover both legacy
relocations and reject changes to the hot clone loop.

The [writer builder](../builds.py) extracts clean archives to the same
source name within each length. Legacy uses
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and its legacy lock. Develop uses
[9e5896d2](https://github.com/milyin/prebindgen/commit/9e5896d2f19e621cab58a7b133bde1f42ae3762f)
and the [adjusted lock](../../../../../../measure.py). Hint uses the
same lock and the disposable tree
`f9683a6b3cdfff94a23002a310a7a683ed057fae` with just `#[inline]` added
to `labelled_storage_put_slice`. The builder verifies the lock, generated
header and Rust wrapper against the selected inputs. The command for
each release is

```sh
cargo build --release --locked -p perftest-c \
    --config profile.release.build-override.opt-level=3 \
    --message-format=json-render-diagnostics --offline
```

[Preparation](campaign.py) checks the library hash and links the client
against each build's own header and library with
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, `-DLEGACY` only for
0.5.1, and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. Each
process reports the library containing the getter via `dladdr`. The
runner checks file identity. Both modern builds use identical C
executables for each mode. The sampler checks all six artifact hashes
per build before and after each series.

## Correctness outside timing

The optimized client, counter build and sanitized client exercise empty
and seeded storage. Absence must contribute zero with no cleanup. The
client takes independent results, destroys storage and checks all
scalars, label presence, distinct owners and length, releasing one
snapshot before checking the next. The public string API exposes length
only. The shared client's untimed ownership checks include batch
snapshots. The C sanitizer flags are
`-fsanitize=address,undefined -fno-omit-frame-pointer`, with
`ASAN_OPTIONS=detect_leaks=1` and `UBSAN_OPTIONS=halt_on_error=1`.
The ordinary Rust releases are uninstrumented.

Only the counter client adds `-DCOUNT` and the
[glibc counter](../../../../../../../storage/counter.c). Each series
uses two fresh processes per build and case. After 100 warmups, each
counts 1,000 reads, checks a sum of 55,000 and asserts 1,000 row drops
except for conditional null, which must have zero. No block drops are
allowed in these loops. Calibration and timed sums must equal 55 times
the call count.

## Timing and interpretation

The [three-build sampler](../../../../../../slots/recovery/recover.py)
shuffles the four cases each round with seed 989. Even rounds start
legacy, develop, hint and then reverse. Odd rounds start in reverse.
Each pair therefore projects to eight ABBA and eight BAAB rounds.
The three comparisons share launches. Each process warms up 100 times,
doubles calls to at least 50 ms, then times twice that count. The
100 ms target is nominal. Setup, final checks and teardown are outside.

Before each attempt, both logical CPUs must be below 10% busy over five
seconds. Exclude the entire series if the sibling is at least 10% busy
over the timing window. The [cutoff](../controls.py) treats idle and
I/O wait ticks as idle and all remaining ticks as busy. Short bursts
remain possible. Keep every attempt and stop at two quiet series per
length.

The [tables](tables.md) give median wall ns per call across 32 launches
per build. Within each round divide B's mean wall time per call by A's,
subtract one and multiply by 100. Report the median of those changes,
inclusive quartiles, separate order medians and the analogous thread
time change. Off CPU is the inclusive p90 of 100 × (1 − thread / wall).
Repeat noise is the inclusive p90 of 32 absolute within-build changes,
100 × |second / first − 1|. The [paired rule](../../../../../../README.md#timing-protocol)
requires at least 14 of 16 signs agreeing with the median and an
absolute median strictly above repeat noise in **each** quiet series,
with the same direction in both. Unresolved comparisons do not establish
equal performance.

## Linked paths

The [address tables](tables.md) report hexadecimal addresses and decimal
sizes. Each of the six whole-library hashes differs from the older
writer build. The source and cache names have matching byte lengths
but different hashes. The generated inputs and release profiles match.
The legacy writer listings match exactly. For each modern build,
`writer_changes` stores every replacement line by one-based line number
in the corresponding [106](../results/106) or [119](../results/119)
listing. Only one instruction changes bytes, a RIP-relative address
for the panic path at entry +0xd2 on develop and +0x337 with the hint.
Two more lines differ in LLVM symbol annotations only. Both hot writer
loops keep their addresses and bytes. These are fresh releases.

- The two ID 55 loops match the earlier linked instructions for each
  ABI. In the full loop the call at `17c6` precedes the success test at
  `17cc`, ID addition at `180b` and drop at `180e`. The control calls
  at `1706`, tests success at `170c`, adds at `1714` and tests the label
  at `1717` before the drop at `1722`. Both start aligned to 64 bytes.
- The legacy getter calls through a GOT slot at +0x15. The relocation
  resolves to the Rust getter at `149b0` or `149c0` for 106 or 119
  bytes respectively. Its null path branches at +0x33 past label
  cloning. The C wrapper copies the successful result back to the caller.
- All four modern getters reproduce the [successful null path](../checks/get.txt)
  byte for byte at the same addresses. Develop keeps the flag in R14B.
  With the hint the getter grows from 510 to 529 bytes, increases the
  frame from 72 to 88 bytes and spills the flag at +0x2c, reloading it
  at +0xa5. Both return without calling out for null.
- Legacy tests the loaded label immediately. Both modern destructors
  load the label and clear the five fields before testing it. The
  94-byte drop moves with the getter. For a live label all three
  destructors release its buffer and 24-byte owner. Branches, code
  generation and placement vary together, so timings cannot isolate
  the cost of a drop, a stack access or a change in alignment.

For the original caller check, compile the pinned 0.5.1
[`perftest.c`](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L274-L289)
against its own include directory with `cc -std=gnu11 -O3 -fno-plt -c`.
Compile [the writer study driver](../../../../../../driver.c) the same
way against each `bindings.h`, adding `-DLEGACY` only for 0.5.1.
In `objdump -dr`, the original `bench_get` adds the ID at `ad8` and
calls the destructor at `ae0`. The driver's `run` branches around
that call at `d1` on legacy and `50a` on develop.

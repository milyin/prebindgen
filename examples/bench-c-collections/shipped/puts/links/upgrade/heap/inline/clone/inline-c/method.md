# Reproduce the matched C comparison

Run here with Bash, Python 3.11 or newer with assertions, GNU objdump
and Git history for both pins. Replay reads the archive without running
a compiler or a timed client. The tree test uses a temporary Git index.

```sh
set -eo pipefail
python3 -B replay_c.py | diff -u tables.md -
python3 -B -m unittest -q test_c
(cd ../reads && python3 -B replay_reads.py | diff -u tables.md - && python3 -B -m unittest -q test_reads)
(cd .. && python3 -B audit_clone.py | diff -u tables.md - && python3 -B -m unittest -q test_clone)
(cd ../../singles && python3 -B replay_singles.py | diff -u tables.md - && python3 -B -m unittest -q test_replay_singles)
(cd ../hint && python3 -B replay.py | diff -u tables.md - && python3 -B -m unittest -q test_hint)
```

## Source and build

Use upstream Rust 1.93.1 (`01f6ddf75`), Cargo 1.93.1 (`083ac5135`),
Rust LLD 21.1.8 on x86-64 Linux, GCC 15.2, binutils 2.46, glibc
2.43 and Python-enabled GDB 17.1. Set `ROOT` to an empty absolute
scratch directory with an 86-byte name. See the [cache
procedure](../../integrated/method.md#resolve-and-build) for a cold cache.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
# python3 -B ../../integrated/check_lock.py --fetch
python3 -B ../../integrated/check_lock.py
python3 -B build_c.py "$ROOT/run"
git diff e8eb363dbeeb89c628245961915b66d32c1f45b2 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a
git diff 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a 47276e60cb811d0556a6f8c14446cb30e0584823
for n in 106 119; do
    python3 -B replay_c.py prepare "$ROOT/run" --prepare-length "$n"
done
python3 -B replay_c.py paths "$ROOT/run"
```

[The builder](build_c.py) reuses the [label-first
builder](../build_clone.py) and checks the exact tree before and
after adding the one attribute. Each length has three fresh Git
archives at the same absolute name. The 92-byte cache name is
shared. Each runs the following command.

```sh
cargo build --release --locked -p perftest-c \
  --config profile.release.build-override.opt-level=3 \
  --message-format=json-render-diagnostics --offline
```

| Side | Git revision or tree | Lock SHA-256 |
|---|---|---|
| legacy | `5e149f869710dfb71162c5af854c20e3ccb44cef` | `05778511f09704a15aff3e77af3bee3dd371fffdc96bbcf0885e3da54e783b2e` |
| develop | `e8eb363dbeeb89c628245961915b66d32c1f45b2` | `a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6` |
| trial | `47276e60cb811d0556a6f8c14446cb30e0584823` | same as develop |

The generator and library both require opt-level 3. The generated
header and Rust bindings must match Git for each build. [The C
probe](layout.c) prints size, alignment and offsets of id, seq,
value, flag and label. The expected values are 40, 8, 0, 8, 16, 24
and 32. The modern Rust row retains its C representation and field
order. Both getter hints, the slice writer and panic handling stay
in place.

## Same libraries and separate checks

[Preparation](campaign_c.py) uses the [read](../reads/collect_reads.py)
and [write](../time_clone.py) fixtures. The two sets of client
directories point to the same three release libraries at each length.
Each benchmark process reports the library via dladdr. The runner
checks file identity and freezes artifact hashes around each series.
In each `links.json`, the top-level executable hashes for each side
are the original builder's callback clients. The measured clients are
under `55`, `7`, `heap` and `control`. Replay matches both manifests
including the library and binding hashes. ID 7 and control also share
the exact same executable bytes. Rebuilding can change hashes and
positions even at the same source length.

Use `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, adding
`-DLEGACY` on 0.5.1. Link the clients with
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. The no-argument
checks cover missing rows, independent snapshots after destruction,
input reuse, mixed labels, replacement, empty clearing and cleanup.
Sanitized C clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`
and run with `ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`.
Heap and extended ownership checks also run with standalone
`-fsanitize=leak -fno-omit-frame-pointer`. Rust remains release-built.

Count clients add `-DCOUNT`. They warm up 100 times and measure
1,000 calls outside timing. The optimized glibc counter reports
allocations, reallocations, requested bytes and frees per call.
ASan hooks see allocations and frees, including their sizes. The
[read counter](../reads/san_count.c) reports released bytes in the
second column. Its arrays follow full null, full text, conditional
null and conditional text for ID 55, then conditional null and text
for ID 7. The [write counter](write_count.c) keeps the heap fixture's
input setup and cleanup separate. It checks balanced bytes during
replacement and leaves the second column zero. Only the optimized
counter measures reallocations. The write `checks.json` arrays give
empty, unlabelled and text in that order. The heap caller uses 14-byte
labels and control uses 13.

## Linked work

The [read debugger](../reads/loop.gdb) follows the first warmup
iteration from the C getter call to just before its next invocation.
The recorder verifies call slots and executed bytes. The legacy
getter enters its Rust helper. Both modern sides require a getter
without a separate row clone. [Read replay](../reads/replay_reads.py)
checks control flow, the ID addition, the optional label test and
the actual drops. The inner column counts the legacy helper.

The [write debugger](../../first/steps.gdb) skips the first heap
write and traces the second modern replacement of 16 live rows.
[Write replay](../audit_clone.py) disassembles recorded bytes and
checks the C entry, calls, return, 16 copy iterations and 16 old-row
drops. The writer comparison with the previous trial keeps local
branches and compares external targets in place of RIP-relative and
direct call displacements. Both traces count a call to an allocator
shim, allocation, String clone or deallocation once and exclude
callee internals. The final read release is a tail jump. Static
symbol sizes include cold paths.

## Timing decision

Give Kotlin first use of timing resources. Select an otherwise quiet
SMT core. The sample command checks paths before timing and resumes
after complete attempts. Preserve both result directories.

```sh
set -eo pipefail
python3 -B replay_c.py sample "$ROOT/run" --cpu 3
python3 -B replay_c.py replay "$ROOT/run"
```

The [read sampler](../reads/collect_reads.py) runs ID 55 full
(`2 1 L 100`) and conditional (`7 1 L 100`), then separately ID 7
conditional (`2 1 L 100`). L is 0 for null or 1 for text. A repeated
loss for trial against either baseline in any read case stops the
campaign. Otherwise the [write sampler](../../sample.py) runs heap
and control with `3 16 L 100` on these same releases.

The [paired protocol](../../../../../../../README.md#timing-protocol)
uses 16 rounds and seed 989 to shuffle cases. Each case visits legacy,
develop, trial, trial, develop, legacy on even rounds. Odd rounds
start with trial and mirror the order. Every direct pair has eight
ABBA and eight BAAB rounds. Pairs share launches. After 100 warmups
each process doubles calls to at least 50 ms then times twice that
many calls. The target of 100 ms is nominal.

Both logical CPUs must be below 10% busy over five seconds before
starting. A sibling at least 10% busy over a series excludes the
whole series. Idle includes I/O wait. Each group stops at two
qualifying series. Read timestamps, CPU ticks, load and artifact
hashes are in `provenance.json`. Write activity is in `host.csv`.
Numbered attempts include `counts.csv` and `samples.csv` with
launch order, calls, wall and thread nanoseconds and checksum.

The tables give median wall ns per call across 32 launches per build.
Paired changes use the median of 16 changes in round means,
100 × (B / A − 1). Replay also shows inclusive quartiles, launch
order medians, thread CPU change and p90 of 100 × (1 − thread / wall).
Repeat noise is the inclusive p90 of 32 within-build differences,
100 × |second / first − 1|. A direction needs at least 14 agreeing
signs and magnitude strictly above noise in both qualifying series,
using unrounded values and the same direction. Short bursts remain
possible. An unresolved comparison cannot establish equivalence.

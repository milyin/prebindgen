# Reproduce the C comparison

Run here with Bash and Python 3.11 or newer, assertions enabled, and
Git history for the two commits below. Replay uses the archived
observations. The tree test creates objects with a temporary Git index.

```sh
set -eo pipefail
python3 -B replay_batch.py | diff -u tables.md -
python3 -B -m unittest -q test_batch
(cd ../inline-c && python3 -B replay_c.py | diff -u tables.md - && python3 -B -m unittest -q test_c)
(cd ../reads && python3 -B replay_reads.py | diff -u tables.md - && python3 -B -m unittest -q test_reads)
(cd .. && python3 -B audit_clone.py | diff -u tables.md - && python3 -B -m unittest -q test_clone)
(cd ../../singles && python3 -B replay_singles.py | diff -u tables.md - && python3 -B -m unittest -q test_replay_singles)
(cd ../hint && python3 -B replay.py | diff -u tables.md - && python3 -B -m unittest -q test_hint)
```

## Source and build

The [matched builder](../inline-c/build_c.py) extracts three clean Git
archives in turn at the same absolute name for each length. It builds
the release library and generator at opt-level 3. The two modern builds
share the [integrated lock](../../integrated/method.md#resolve-and-build).
The trial replaces only the derived row clone with the explicit
label-first copy and adds one inline attribute. The intermediate tree
lets the builder check the two edits separately. Both existing getter
hints, the slice writer, generated wrappers and panic boundary stay in place.

| Build | Git commit or tree | Lock SHA-256 |
|---|---|---|
| legacy (0.5.1) | `5e149f869710dfb71162c5af854c20e3ccb44cef` | `05778511f09704a15aff3e77af3bee3dd371fffdc96bbcf0885e3da54e783b2e` |
| develop | `e8eb363dbeeb89c628245961915b66d32c1f45b2` | `a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6` |
| trial | `47276e60cb811d0556a6f8c14446cb30e0584823` | same as develop |

Use x86-64 glibc Linux, upstream Rust 1.93.1 (`01f6ddf75`), Cargo
1.93.1 (`083ac5135`), Rust LLD 21.1.8, GCC 15.2, binutils 2.46 and
Python-enabled GDB 17.1. Set ROOT to an empty absolute scratch directory
with an 86-byte name. Give Kotlin first use of timing resources.
Populate the cache from a local Cargo registry or use the fetch line.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
# python3 -B ../../integrated/check_lock.py --fetch
python3 -B ../../integrated/check_lock.py
python3 -B ../inline-c/build_c.py "$ROOT/run"
git diff e8eb363dbeeb89c628245961915b66d32c1f45b2 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a
git diff 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a 47276e60cb811d0556a6f8c14446cb30e0584823
# Prepare both lengths together, or call prepare(root, n) as each set finishes.
python3 -B replay_batch.py prepare "$ROOT/run"
python3 -B replay_batch.py sample "$ROOT/run" --cpu 3
python3 -B replay_batch.py replay "$ROOT/run"
```

The build command in each archive is
`cargo build --release --locked -p perftest-c --config profile.release.build-override.opt-level=3 --message-format=json-render-diagnostics --offline`.
The cache name is 92 bytes. A new build can change hashes and code
placement even with the same lengths. Save the complete new
`run/archive` directory and the output of the last command together.

## Clients and checks

[Preparation](collect_batch.py) checks each generated header and Rust
binding against its Git snapshot and compiles the [layout
probe](../inline-c/layout.c) with the matching header. The expected
size, alignment and offsets of id, seq, value, flag and label are
40, 8, 0, 8, 16, 24 and 32. Each group links to that side's one
release library at that length. Every client reports its actual
library with dladdr. Preparation and sampling check file identity,
and hashes cover the inputs, bindings, libraries and clients. The
top-level time and count hashes in each build are the original builder's
callback clients. Use the nested batch, writes and slots hashes for
this experiment. [106-byte manifest](archive/106/links.json) and
[119-byte manifest](archive/119/links.json) record the checks.

Compile with `cc -std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
adding `-DLEGACY` on 0.5.1. Link with
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. C ASan and UBSan
clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`
with `ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`.
Rust stays release-built. In each command L is 0 for null or 1 for
the 14 bytes of `hello, payload`.

| Fixture | Operation | 0.5.1 arguments | Both modern builds |
|---|---|---|---|
| [batch](../../../../../../../reads/reads.c) | get_vec | `4 16 L 100` | `4 16 L 100` |
| [writes](../../../../../../../slots/slots.c) | put_by_read | `7 1 L 100` | `7 1 L 100` |
| writes | put_by_read_and_update | `8 1 L 100` | `8 1 L 100` |
| [slots](../../../../../../../slots/cleanup/reads.c) | get_into_init | `0 1 L 100` | `0 1 L 100` |
| slots | get_into_uninit | `1 1 L 100` | `2 1 L 100` |

Both modern slot builds use the [retirement study's
substitution](../../../../../../../slots/cleanup/retire/compare_reads.py).
The conditional loop includes the pinned header and calls
`retire_labelled_row(p)`. The original 0.5.1 vacant loop drops a
present string. Live reads replace an initialized row and leave final
cleanup outside timing. Batch reads include traversal and full cleanup.
The no-argument optimized, counting and sanitized clients exercise
absence, reuse, independent copies, sequence ordering and cleanup.
A stored sequence of 73 must coexist with 74 in the caller. A miss
must preserve the old live pointer and fields and every byte of a
poisoned vacant slot. Batch checks retain two independent views and
two individual results across destruction.

Separate `-DCOUNT` clients warm up 100 times then count 1,000 calls.
The [glibc counter](../../../../../../../../storage/counter.c) measures
allocations, reallocations, requested bytes and frees. The [sanitizer
hooks](../inline-c/write_count.c) check allocation and release events
and byte balance during replacement. Their second column is a
placeholder. Only the optimized counter measures reallocations.
The manifests list per-call results in the operation order above,
null then text. Each attempt also repeats the optimized counts in
two fresh processes per build and case.

## Linked work

[entries.inspect](../hint/entries.py) resolves modern calls with
nm, objdump and ELF relocations. The listings include addresses, byte
sizes, normalized instruction hashes and selected targets. [GDB](calls.gdb)
runs each timing client separately with a final argument of 1, stopping
during warmup. It locates the mapped library, breaks on the second
loop call to the export, skips one additional seeding call for
put_by_read, and records selected entry addresses until the next
invocation. The hits arrays in the manifests are in the same order as
the counts. Replay resolves these addresses against the recorded
symbols, including Vec and String clones, the update's borrowed writer
on both modern links and the cleanup calls. The [tables](tables.md)
show helper entry addresses and byte sizes, using Vec.clone for batches.

## Timing decision

Use the [matched rule](../inline-c/method.md#timing-decision). The
runner finishes batches at both lengths before writes, then slots.
Within each group it alternates lengths, taking the first two qualifying
series for each. Restart resumes after whole attempts. Every five-second
preflight requires less than 10% busy on both logical CPUs. A sibling
at or above 10% busy during timing excludes the entire series. Idle
includes I/O wait. Each provenance file retains preflight checks,
timestamps, load averages, cumulative ticks and artifact and CSV hashes.
These boundary measurements can miss short bursts.

The [shared scheduler](../../../../../../../slots/recovery/recover.py)
shuffles cases with seed 989 over 16 rounds. Even rounds run legacy,
develop, trial, trial, develop, legacy. Odd rounds reverse the first
three and mirror again. Each direct comparison gets eight ABBA and
eight BAAB rounds. Paired comparisons share launches. Each fresh
process warms up 100 calls, doubles batches through 50 ms, then times
twice as many calls. The target is nominal. Raw samples include calls,
wall and thread nanoseconds and sums of 120 per batch, 55 per slot
read and zero for writes. Writers also check the final stored row.

The tables report median ns per call across 32 launches per build.
Within each round divide the trial mean by the baseline mean, subtract
one and multiply by 100. Show the median, inclusive quartiles, both
order medians, thread CPU change and inclusive p90 of
100 × (1 − thread / wall). Only wall time decides. Repeat noise is
the inclusive p90 of 32 within-build differences per comparison,
100 × |second / first − 1|. In each qualifying series at least 14
signs must agree with the median and its unrounded magnitude must
exceed repeat noise. Both series must clear in the same direction.

## Interrupted batch

The 119-byte batch run stopped after ten complete series and during
the next attempt. The [saved files](archive/119/batch-interrupted)
contain all 12 allocation records, an empty timing file and a
[manifest](archive/119/batch-interrupted/partial.json) with their
hashes and the timing file's UTC modification time. The process did
not persist any timing rows or host stamps for this attempt. It is
excluded. I moved the incomplete directory aside, verified the hashes
of all six original builds and every completed series, then resumed
with the same sample command. Series 11 is the fresh run of all 16
rounds. No launches from the interruption enter a timing comparison.

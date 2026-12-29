# Reproduce the single-row comparison

Run here with Bash, Python 3.11 or newer, Git history for both release
pins and assertions enabled. Replay checks the recorded runs without
rebuilding or timing. The tree test uses a disposable Git index. The
last two commands check the preceding write and single-read archives.

```sh
set -eo pipefail
python3 -B replay_reads.py | diff -u tables.md -
python3 -B -m unittest -q test_reads
python3 -B ../audit_clone.py | diff -u ../tables.md -
python3 -B ../../singles/replay_singles.py | diff -u ../../singles/tables.md -
```

## Builds

Use upstream Rust 1.93.1 (`01f6ddf75`), Cargo 1.93.1 (`083ac5135`),
Rust LLD 21.1.8 on x86-64 Linux, GCC 15.2, binutils 2.46, glibc
2.43 and Python-enabled GDB 17.1. Choose an empty absolute scratch
directory with an 86-byte name as `ROOT`. Use the
[integrated cache procedure](../../integrated/method.md#resolve-and-build).
Only the fetch step needs network access with a cold cache.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
# python3 -B ../../integrated/check_lock.py --fetch
python3 -B ../../integrated/check_lock.py
python3 -B ../build_clone.py "$ROOT/run"
git diff e8eb363dbeeb89c628245961915b66d32c1f45b2 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a
python3 -B ../../builds.py "$ROOT/run" legacy
python3 -B collect_reads.py prepare "$ROOT/run"
python3 -B replay_reads.py --paths-only "$ROOT/run/reads"
```

The [builder](../build_clone.py) recreates the exact trial tree
`31d67cdd7ad6a1f688828a972dca1b2c43eafe8a` from
[develop](https://github.com/milyin/prebindgen/commit/e8eb363dbeeb89c628245961915b66d32c1f45b2).
Only the Clone implementation changes. Field order, both inline
hints, the generated panic boundary and the slice writer stay intact.
Both modern archives use lock SHA-256
`a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6`.
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
uses its historical lock. Each length uses one absolute source name
for all three clean Git archives and the same 92-byte cache name.
The release command is

```sh
cargo build --release --locked -p perftest-c \
  --config profile.release.build-override.opt-level=3 \
  --message-format=json-render-diagnostics --offline
```

The [106](results/106/links.json) and [119](results/119/links.json)
records include commands, profiles, source and cache name hashes,
tool versions, linked positions and artifact hashes. The builder
verifies the generated header and Rust bindings against Git.
The top-level executable hashes within each build are the builder's
callback clients. The measured clients are under `55` and `7`.
Each process reports the library containing the getter via `dladdr`.
The sampler checks file identity at launch and checks all six artifact
hashes for each side before and after each series. A fresh build can
have different whole-file hashes even with the same source lengths.

## Ownership and cleanup

[Preparation](collect_reads.py) compiles both unchanged clients
with `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only for 0.5.1 and
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. Each runs without
arguments in optimized, counting and sanitized modes. The
[ID 55 client](../../../../../../../reads/reads.c) checks absence,
zero sum and no drops on missing rows. It takes two single results
and two batches, destroys storage, verifies distinct live owners,
checks scalars, presence and length, and releases earlier snapshots
before checking later ones. The public string API exposes length.
The [ID 7 client](../../../../../../../driver.c) also checks the
caller-owned input and snapshots after storage destruction.

Sanitized C clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`
with `ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`.
The Rust releases are uninstrumented. Both counting variants add
`-DCOUNT`, warm up 100 times, then count 1,000 successful reads.
ID 55 checks 1,000 row drops except for conditional null, which must
have zero. It also checks zero batch drops. The optimized
[glibc counter](../../../../../../../../storage/counter.c) runs twice
per case and build in separate processes before each timing window.
Its CSV columns give allocations, reallocations, requested bytes and
frees per call. The [sanitized counter](san_count.c) uses allocator
hooks so ASan can track the same owners. The `sanitized` arrays in
each build record give allocations, **released bytes**, requested
bytes and frees per call, in full null, full text, conditional null,
conditional text order for ID 55 and conditional null, text for ID 7.
Only the glibc counter distinguishes reallocations.

## Linked paths

The [debugger script](loop.gdb) follows the first warmup iteration
in each optimized timing binary. Run it via the preparation command.
The recorder verifies the C call slots with `readelf -Wr`, resolves
library-relative relocations with `nm`, and compares each executed
instruction's bytes in memory with `objdump -dw`. Each trace starts
at the C getter call and ends just before the next one. Addresses
are relative to the client (`c`) or library (`l`). Filename suffix 0
means null and 1 means text. The three symbols are `single` (ID 55
full), `conditional` (ID 55 conditional) and `run` (ID 7 conditional).

The trace enters both public calls, the legacy Rust getter and the
trial row clone. A call to an allocator shim, allocation, String clone
or deallocation counts once. The last deallocation is a tail jump.
Their internals are excluded. [Replay](replay_reads.py) checks file
hashes, linked addresses, branch edges, call slots, nested returns,
the ID addition, conditional label test and sequence of cleanup calls.
The inner column in the [tables](tables.md) is the Rust getter on
0.5.1 and the row clone on trial. Instruction counts describe these
paths and cannot assign a cost to individual instructions.

## Timing

Give JNI first use of timing resources. Select an otherwise quiet SMT
core. Run the following after checking the linked paths. Rerunning the
sample command resumes after complete attempts on the same binaries.

```sh
set -eo pipefail
python3 -B collect_reads.py sample "$ROOT/run" --cpu 3
python3 -B replay_reads.py "$ROOT/run/reads"
```

The [three-way sampler](../../../../../../../slots/recovery/recover.py)
runs ID 55 first, then ID 7 separately. Each series has 16 rounds
with case order shuffled using seed 989. For each case, even rounds
launch legacy, develop, trial, trial, develop, legacy. Odd rounds
reverse the initial three and mirror them again. Each direct pair
has eight ABBA and eight BAAB rounds. Comparisons share launches.
ID 55 uses `2 1 L 100` and `7 1 L 100`. ID 7 uses `2 1 L 100` in the
other executable. L is 0 for null or 1 for text. Each process warms
up 100 times, doubles to at least 50 ms, then times double that
count. The 100 ms target is nominal. Setup, validation, teardown
and allocation counting are outside the timed interval.

Both logical CPUs must be below 10% busy over five seconds before
starting. A sibling at least 10% busy over the timing window excludes
the entire series. Idle includes I/O wait. Each group's
`provenance.json` includes start and end ticks, UTC, load, frozen
hashes and all attempts. Numbered directories contain `samples.csv`
(calls, wall and thread CPU nanoseconds and sum) and `counts.csv`.
Stop at two qualifying series per length and client. Short bursts
can still affect an accepted series.

The [paired rule](../../../../../../../README.md#timing-protocol) uses
the median of 16 changes in round means, 100 × (B / A − 1). The
tables also give inclusive quartiles, order medians, thread CPU
changes, median wall ns per call across 32 launches per build and
p90 of 100 × (1 − thread / wall). Repeat noise is the inclusive
p90 of 32 within-build changes, 100 × |second / first − 1|. A
direction requires at least 14 agreeing signs and magnitude strictly
above noise using unrounded values, with the same direction in both
qualifying series. Unresolved pairs do not establish equivalence.

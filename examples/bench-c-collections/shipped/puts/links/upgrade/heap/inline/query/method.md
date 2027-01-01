# Reproduce the query workspace comparison

Use Bash and Python 3.11 or newer in this directory with the Git history
for the pins. Replay reads the committed files without invoking Cargo or
timing anything. The earlier series retain their own locks and commands.

```sh
set -eo pipefail
python3 -B -m unittest -q test_query
python3 -B audit_query.py --links-only | diff -u links.md -
python3 -B audit_query.py | diff -u tables.md -
(cd ../integrated && python3 -B -m unittest -q test_integrated)
python3 -B ../integrated/audit_integrated.py | diff -u ../integrated/tables.md -
python3 -B ../../../../../../batches/replay.py | diff -u ../../../../../../batches/tables.md -
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B ../../../../replay.py --review
```

## Build

Start with an empty absolute directory whose name occupies 86 bytes in
`ROOT`. Use upstream x86-64 Linux rustc 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`), Rust LLD 21.1.8, GCC 15.2, binutils 2.46 and glibc 2.43.
The recorded run used Python 3.14.9. Omit the fetch command if the cache
is populated.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3 RUSTUP_TOOLCHAIN=1.93.1
python3 -B release.py lock | sha256sum
python3 -B release.py check --fetch
python3 -B release.py check
python3 -B check_workspace.py
python3 -B release.py build
python3 -B clients.py prepare
python3 -B audit_query.py --links-only "$ROOT/run/results"
```

[The lock helper](release.py) inserts just the local package `query-c`
version 0.5.1 before `quote`. Its dependencies are `konst`, `perftest-flat`,
`prebindgen-c`, `prebindgen-runtime` and `syn 2.0.119`. The helper checks
the entire parsed lock and SHA-256. The legacy lock stays separate.

| Input | SHA-256 |
|---|---|
| 0.5.1 | `05778511f09704a15aff3e77af3bee3dd371fffdc96bbcf0885e3da54e783b2e` |
| [Parent](https://github.com/milyin/prebindgen/commit/19246ae63c7cac65e108626ff9c570337660bafd) | `a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6` |
| [Query merge](https://github.com/milyin/prebindgen/commit/fed9d6d34c25a93b1581d5a8b21a716eb149c508) | `eb2ffaa6061d87b7bde2974b8974b1342d216849d7f1698d4d076432e98fcec9` |

The parent lock gave exit 101 on the merge for both the locked tree
and the release build. The check repeats the tree failure, allows
offline resolution in that disposable archive and requires byte equality
with the new lock. It runs `cargo tree --locked --offline -p perftest-c`
in three clean archives. After replacing the absolute root with `SOURCE`
and stripping outside whitespace, both modern trees have 128 lines and
digest `bfeb5c6f5ca6949d9e02ad012df0ed39ad6fbddc85aaac72eb6a964e2e0b66af`.
The legacy tree has 143 lines. [The separate drift check](check_workspace.py)
uses HEAD so future membership changes can fail without invalidating
historical replay. Adding another local package in a disposable copy
triggered exit 101 as expected.

The [builder](../../../../../../../storage/callbacks/compare.py) runs
`cargo build --release --locked --offline -p perftest-c --config profile.release.build-override.opt-level=3`
with JSON diagnostics. Library and generator must both show opt-level 3
and disabled debug assertions. For each length both releases use the
same source directory in turn, a 92-byte cache path and three jobs.
Each build starts from a clean Git archive. The generated benchmark
header and Rust must match their commit, including all six files in
the modern generated directory. There are no custom linker scripts.

## Verify the clients and links

[Preparation](clients.py) uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only for 0.5.1, and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Separate counters add `-DCOUNT` and [counter.c](../../../../../../../storage/counter.c).
Separate C sanitizer builds add `-fsanitize=address,undefined -fno-omit-frame-pointer`
and run with `ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`.
Rust remains an ordinary release build throughout.

* [Heap](../../heap.c) reuses the 16-row allocation and checks that
  caller labels survive both writes. It frees the input and verifies
  independent snapshots after replacement, clear and store destruction.
  The first null write replaces 16 text rows. The first text write
  replaces one null row. Labels have 14 bytes.
* [Control](../../../../../../driver.c) embeds the array, uses 13-byte
  labels and replaces like with like. Separate [ownership](../../../ownership.c)
  and [clear](../../../../../empty/clear.c) checks cover mixed rows and
  retained copies. Setup and final cleanup stay outside the clock.
* The [ID](../../../../../../ids/ids.c) subscriber adds IDs 0–15 to
  120 with or without text. Its audit checks order and fields on repeated
  calls across two stores, with a single context release.
  The [weighted](../../../../../../../storage/callbacks/dispatch.c)
  subscriber counts deliveries and adds
  `(i + 1) * (id + label_length)` for each row, starting at `i = 0`.
  IDs 7–22 yield 2,312 without text and 4,080 with 13-byte labels.
  Both clients drop caller rows before dispatch and preserve per-row
  updates. Neither substitutes a subtotal.

Each no-argument check and each counter and timed launch uses `dladdr`
and file identity. The same library backs all four clients on each
side and length. The sampler checks input and binary hashes around
each attempt. Whole-file hashes can change with embedded path names.

The [link audit](audit_query.py) reads the archived instructions, compares
both heap loops and the control call against the [previous links](../integrated/results)
and checks dispatch and subscriber code against the [batch study](../../../../../../batches/results).
The build resolves indirect calls with ELF relative relocations. Replay
checks the writer target, the batch call displacement and slot, full
normalized entries, writer bytes and subscriber instructions. Normalization
zeros RIP-relative disp32 and direct call rel32, retaining local branches
and opcodes. Inspect a difference before measuring.

## Collect

The [measured revision](https://github.com/milyin/prebindgen/commit/f7afb7c67502fe2b133b02e11b8d9e68bb97ba21)
has the same sampler, clients, build inputs and pins as this replay.
After the JVM trials, the initial two-second check measured 0.94 busy
CPUs across the host, 5.05% on CPU 3 and 3.50% on CPU 7. This allowed
the sampler to start. Every attempt still needed its own checks below.

Give Java and Kotlin first use of the host. On a free SMT core, use
the same logical CPU for the full comparison. The command resumes
after complete series. Preserve the entire results directory.
For a paused run, `python3 -B audit_query.py --attempts-only "$ROOT/run/results"`
verifies every recorded attempt, including exclusions, and prints no
two-series decisions. The default replay below requires all eight groups
and two quiet series in each. The Clears column applies to an individual
series only. Excluded series never contribute to a decision.

```sh
python3 -B clients.py sample --cpu 3
python3 -B audit_query.py "$ROOT/run/results"
```

The [paired protocol](../integrated/method.md) uses arguments
`3 16 LABEL 100` for writes and `6 16 LABEL 100` for callbacks, with
0 for null and 1 for text. Each process warms up 100 times, doubles
calls until 50 ms, then times twice that count. Each series has 16
rounds, shuffling labels with seed 989 and alternating ABBA and BAAB.
Both siblings must be below 10% busy over five seconds before launch.
At or above 10% sibling activity across a series, exclude the whole
attempt and retain it. Stop at two qualifying series per client and
length. Counter processes run separately before timing.

Tables give median wall ns per call over 32 launches per side.
Within each round, average the two per-call times on each side and
take 100 × (B / A − 1). Report the median, inclusive quartiles, both
order medians and the corresponding thread CPU median. Off CPU is the
inclusive p90 of 100 × (1 − thread / wall). Repeat variation is the
inclusive p90 of the 32 within-side values 100 × |second / first − 1|.
A gain or loss requires at least 14 agreeing signs and magnitude
strictly above repeat p90 in each series, in the same direction.
Use unrounded values. All other outcomes remain open.

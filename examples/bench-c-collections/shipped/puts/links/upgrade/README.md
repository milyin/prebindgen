# Storing 16 rows after an in-place upgrade

A C caller keeping 16 unlabelled rows still saw a slowdown when
upgrading in the same 106-byte directory. In the first series,
`storage_put_slice(s, rows, 16)` took 49.37 ns on 0.5.1 and
`labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, 16})`
took 52.79 ns on develop. **The loss survives an in-place upgrade.**
At 119 and 120 bytes, the same upgrade made unlabelled writes faster.

The [heap-array follow-up](heap/README.md) compares the original
0.5.1 caller and its migration alongside this driver on the same
106- and 119-byte release pairs.

## Results

Positive paired changes mean develop took longer. Columns give the
two series in order. Positions are A/B writer addresses modulo 64.
The [full tables](tables.md) give the wall and thread measurements,
order splits, agreement counts, quartiles and noise for every case.

| Comparison | Root bytes A/B | Writers | Null change | Null p90 | Null result | Text change |
|---|---|---|---:|---:|---|---:|
| Same | 105/105 | 16/32 | +3.30 / +2.55% | 3.02 / 3.14% | Unresolved | +2.26 / +1.60% |
| Same | 106/106 | 16/48 | +6.87 / +7.47% | 6.75 / 5.75% | Loss | +0.88 / +1.05% |
| Same | 119/119 | 32/0 | −17.33 / −17.96% | 5.07 / 6.25% | Gain | −2.28 / −0.80% |
| Same | 120/120 | 32/0 | −16.54 / −18.12% | 13.96 / 6.06% | Gain | −1.10 / −1.16% |
| Unequal | 105/106 | 16/48 | +7.22 / +7.06% | 3.39 / 2.89% | Loss | +0.45 / +1.36% |
| Unequal | 119/120 | 32/0 | −17.78 / −18.34% | 4.94 / 8.17% | Gain | −0.52 / −1.10% |
| Matched | 119/105 | 32/32 | −2.17 / −2.95% | 11.41 / 7.53% | Unresolved | −0.50 / −0.60% |
| Matched | 120/105 | 32/32 | −2.34 / −1.98% | 18.99 / 10.95% | Unresolved | −0.15 / +0.91% |

**Losses.** At 106/106 the unlabelled write was slower in 16 and
15 rounds. Holding B at 106 and shortening A by one byte preserved
the positions and the loss. Both orders and thread time agree.

**Gains.** At 119/119, lengthening B by one byte and then A by
one byte left both positions fixed. B was faster without labels
in every round of all three comparisons.

**Unresolved.** Holding A at 105 and shortening B from 106 to 105
moved B's writer from 48 to 32. The median still favored A, but the
second series agreed in only 13 rounds and missed the noise threshold.
No one-byte step reversed the median direction in either label case.
These are differences between whole-call comparisons. The data do
not isolate the cost of a byte or a writer position.

All labelled controls were unresolved. **No repeatable extra cost
emerged at comparable positions.** None of the four same-root pairs
matched writer offsets across ABIs. The two additional comparisons
use all combinations of these ordinary builds with both wrappers
and both writers at offset 32. All four unlabelled medians favored B
slightly, well inside repeat noise. These comparisons change source
length across releases. They cannot rule out a smaller forwarding
cost, separate it from the caller or hold other linked code fixed.

The [independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
still matters. It found 44 slower rounds out of 48 at 16/48.
Replaying its three series gives +9.84%, +8.98% and +10.08% against
repeat p90 of 2.36%, 15.53% and 5.95%. Series 1 and 3 cleared. The
[previous upstream links](../README.md#normal-links) reproduced
the loss at 16/48 and showed a gain at 32/0. Neither a different
layout nor an unresolved comparison establishes release recovery.

## What the caller does

The [unchanged driver](../../../driver.c#L150-L152) seeds storage and
repeatedly writes the same 16 caller-owned rows. Each call clones the
new batch and drops the old one. The 100 ms arguments are `3 16 0 100`
for null labels and `3 16 1 100` for 13-byte labels. Calibration doubles
the number of calls until it reaches half the target, then times twice
that many. Setup, validation and destruction are outside the interval.

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [reviewed develop](https://github.com/milyin/prebindgen/commit/2d3c591fdfcca05bdeabc19e064c27f67738f98f).
For each length [build.py](build.py) extracts A with `git archive`,
builds it and moves the outputs aside. It deletes that disposable
source tree including Cargo's target directory before extracting B at
the **same absolute name**. Lengths count filesystem bytes. Only the
padding length differs between roots. Each provenance file records
the length and SHA-256 of both resolved names and of the shared cache
name. The library hashes cover the actual unmodified links.

## Following the linked call

The [105](results/105.json), [106](results/106.json),
[119](results/119.json) and [120](results/120.json) byte traces record
the caller loop and wrapper success instructions in hex, the two
indirect slots, resolved targets and normalized writer hashes. The
[inspection code](../diagnostics.py) follows both GOT entries. It masks
the call displacements in the caller and wrapper. In the 604-byte
writer it masks RIP-relative references and direct external call
displacements, preserving branch distances and register choices.
All eight normalized writers have the same SHA-256. Per ABI, the
caller executable, wrapper success instructions after normalization
and writer target names also match across lengths.

As in the [earlier disassembly](../README.md#following-the-call), A
uses LEA to address the inline array and calls at 0x24d3. B uses a
hoisted pointer and calls at 0x2231. Both pass the loan in registers.
The differing handle and null checks, register saves and panic paths
remain intact. Both writers allocate 640 bytes at +0x46, skip absent
labels at +0xde and release the old allocation at +0x1e1.

The source name occurs once in A and six times in B. At 105 → 106,
B's `.rodata` grew by eight bytes and the wrapper and writer moved
forward 16 bytes each. A's `.rodata` and both addresses stayed fixed.
At 119 → 120 both sizes and all four addresses stayed fixed.
The unequal-root traces match the earlier upstream pairs, including
the caller, wrapper and writer positions. All four whole-library hashes
differ from the previous publication.

## Reading the evidence

[All paired tables](tables.md) come from [raw samples, host ticks,
allocation counts, linked traces and build records](results). A directory
named A-B gives the two source lengths. The unequal pairs reuse the
corresponding executables and libraries from the equal pairs through
symlinks. They have their own timing launches. The sampler checks
the loaded library on each launch with `dladdr` and verifies file hashes
before and after each series. It schedules all six comparisons once
before repeating them. [matched.py](matched.py) then takes every
additional A/B combination where the wrapper and writer each match
their counterpart modulo 64, running two series in the same way.
The sampler shuffles label settings with seed 989 in each
16-round series. Even rounds run ABBA, odd rounds BAAB.

A and B ns are medians over 32 launches each. For each round divide
B's mean of two wall times per call by A's, subtract one and multiply
by 100. The [project rule](../../../README.md#timing-protocol) requires
at least 14 of 16 changes to agree with the median sign and its
magnitude to exceed the inclusive p90 of 32 repeat differences
(`100 × |second / first − 1|`). Both series must clear in the same
direction. Unresolved comparisons do not establish parity. The tables
include each launch order, the same calculation on thread times,
and p90 of `100 × (1 − thread / wall)`. Host CSVs record UTC, load
averages and total and idle plus I/O wait ticks per logical CPU.

All 2,048 timing launches and 192 counter rows are included. CPU 3
on the shared i7-7700K ran the timings after compilation finished.
Its sibling CPU 7 was 0.89–5.63% busy across the six primary comparisons
and 2.52–8.72% across the two matched controls. Some repeats varied
substantially, especially in the matched controls. The noise rule
includes those launches.

## Ownership and counts

Separate optimized and ASan/UBSan C checks with leak detection ran
against all eight release Rust libraries. The [extra verification
client](ownership.c) alternates nonempty, empty and absent labels,
replaces storage twice, frees the input, saves a snapshot, clears
storage with a null view and destroys it before checking all 16 rows
in order. The [empty test](../../empty/clear.c) also clears with a
live array and checks that replacing a full labelled batch releases
33 allocations. The ordinary driver checks independent snapshots,
reads and take. The [develop client](../../placement/mixed.c)
additionally checks mixed labels including embedded NUL.

The separate counters make 1,000 calls after seeding. Each empty
write used zero allocations, each unlabelled write used one (640
bytes), and each labelled write used 33 (1,232 bytes). Every count
balanced with frees and there were no reallocations. Each series
includes two counter processes per release and case.

## Reproduce

Run here in Bash with Python 3 and both Git objects available. The first
command checks the committed data, including the correspondence
between every unequal pair and its two equal-root builds. The rest
replay the earlier studies and the original review.

```sh
set -eo pipefail
python3 -B audit.py | diff -u tables.md -
python3 -B ../replay.py | diff -u ../tables.md -
python3 -B ../../../slots/forwarding/compare_calls.py | diff -u ../../../slots/forwarding/tables.md -
python3 -B ../../placement/placement.py
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B ../replay.py --review
```

For a new run, set `ROOT` to an empty absolute scratch directory
and put upstream x86-64 Linux Rust 1.93.1 (`01f6ddf75`) and Cargo
1.93.1 (`083ac5135`) first on PATH. The measured scratch name was
86 bytes and the cache name 92. Use a short enough name for the
builder to pad all four source roots. The original host used GCC
15.2, binutils 2.46, glibc 2.43 and Python 3.14.9. Choose an available
quiet logical CPU. Rebuilds can differ in hash and layout. Inspect
the resulting traces before comparing times.

```sh
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
# Populate a fresh cache from both locks before the eight offline builds.
python3 -B - <<'PY'
from build import PINS, measure, run
import os, shutil, subprocess
from pathlib import Path
for side, rev in PINS.items():
    dest = Path(os.environ["ROOT"]) / ("fetch-" + side)
    dest.mkdir()
    with subprocess.Popen(["git", "archive", rev], cwd=run.ROOT, stdout=subprocess.PIPE) as archive:
        subprocess.run(["tar", "-x", "-C", dest], stdin=archive.stdout, check=True)
        assert archive.wait() == 0
    if side == "legacy":
        shutil.copyfile(measure.compare.LOCKS[side], dest / "Cargo.lock")
    else:
        (dest / "Cargo.lock").write_text(measure.lockfile())
    subprocess.run(["cargo", "fetch", "--locked", "--target", "x86_64-unknown-linux-gnu"],
                   cwd=dest, check=True)
PY
python3 -B build.py "$ROOT/run" --offline
python3 -B collect.py "$ROOT/run" --cpu 3
python3 -B matched.py "$ROOT/run" --cpu 3
python3 -B audit.py "$ROOT/run/results"
```

The [builder](../../../../storage/callbacks/compare.py) uses the legacy
lock and [adjusted develop lock](../../../measure.py), `--release --locked`
and `--config profile.release.build-override.opt-level=3`. Both generator
and library profiles must report opt-level 3. Each library carries
the LLD 21.1.8 stamp. Generated headers and Rust bindings match their
Git pins. The C flags are `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`
with `-DLEGACY` on A, linking `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Only the counters add `-DCOUNT` and `counter.c`. Only the sanitized
clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`.

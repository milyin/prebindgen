# One subtotal per weighted C callback

A C subscriber weighting 16 rows by position can recover the unlabelled
slowdown by updating its sum once per callback. For IDs 7–22, both
versions add 2,312 without text and 4,080 with 13-byte labels. With the
normal link on this host, the migrated subscriber went from about
22 ns to 11 ns per unlabelled batch. The original 0.5.1 loop took
about 18 ns.

**Consider this option for synchronous, unlabelled batches when the
subscriber only needs the total after delivery.** The unlabelled gain held at both original callback positions.
For all-text batches the change within develop remains unresolved.
Keep the [original weighted loop](../../storage/callbacks/dispatch.c)
as the release comparison.

## What the two quiet series showed

The [earlier paired comparison](../batches/README.md) measured an
18.55% and 18.11% unlabelled loss for the original subscriber. The
[full tables](tables.md) show that comparison alongside the new variants.
Below, negative changes mean less wall time per batch. Each cell gives
the two paired medians for unlabelled batches.

| Callback position | Original migration | Subtotal on 0.5.1 vs original | Subtotal on develop vs original develop | Migrated subtotal vs original 0.5.1 |
|---|---:|---:|---:|---:|
| Normal | +18.58%, +18.42% | −38.24%, −38.17% | −49.44%, −49.67% | −40.10%, −40.35% |
| Both at 48 | +0.45%, +0.37% | −38.48%, −38.28% | −38.99%, −38.65% | −38.94%, −38.56% |
| Both at 0 | +2.09%, +2.64% | −47.99%, −47.62% | −49.83%, −49.79% | −48.75%, −48.67% |

The original migration did not clear noise at either matched position.
The last three columns each cleared the rule at **all three positions**,
with every round faster and both orders and thread CPU agreeing.
Changing where the original loop starts affects the size of the gain.
The gain survives matching the starts, though the two loop bodies also
differ in layout. These comparisons cannot assign a cost to Rust
dispatch or isolate a single machine instruction.

**With text**, the original migration saved 21.62% and 21.75% with
normal links. Adding the subtotal on develop changed time by +0.84%
and +0.93%, inside 1.22% and 6.83% noise. On 0.5.1 it changed time
by −8.92% and −9.60%, clearing noise only once. Neither within-release
text change cleared the rule at both repeats of either matched position.
The develop subtotal still beat the original 0.5.1 loop by 21.04% and
21.39% normally and 12–18% at matched positions. A small text penalty
on develop remains possible. Mixed batches were checked for correctness
only. Measure the actual label mix before switching a text-heavy caller.

**Migrating an existing subtotal** saved 2.96% and 3.30% without
text on the normal links. Neither matched placement confirmed this small
difference. With text the normal links saved 13.03% and 13.43%. The
difference cleared the rule at 0 and remained unresolved at 48.

The [host table](tables.md#host-activity) covers CPU 3 and sibling 7 on
a shared i7-7700K. Use normal series 2 and 3 and series 1 and 2 at each
matched position. The first normal series had 18.77% sibling activity.
It is included separately, with every launch retained. All 112 count
samples showed zero dispatch allocations, reallocations, requested bytes
and frees.

## What the subscriber changes

A synchronous subscriber that reads its total after delivery can accumulate
the weighted rows locally. The [patch](subtotal.patch) applies to a scratch
copy of [dispatch.c](../../storage/callbacks/dispatch.c). The release
comparison keeps the original source and normal link.

```c
// Original
for (size_t i = 0; i < len; ++i) c->sum += (i + 1) * read_row(&rows[i]);

// Subtotal
uint64_t subtotal = 0;
for (size_t i = 0; i < len; ++i) subtotal += (i + 1) * read_row(&rows[i]);
c->sum += subtotal;
```

Both loops count one delivery and read the row ID plus the byte length of
a present label. Unsigned addition preserves the accumulated total, including
wraparound. A caller that needs intermediate sums during delivery must keep
updating per row. Neither loop retains or releases a borrowed slice, row
or label.

| Client | Shipped library | Subscriber | Timed dispatch |
|---|---|---|---|
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | Original | `storage_callback_vec(s, handler)` |
| B | [develop](https://github.com/milyin/prebindgen/tree/46fa9e5d95e5ee3bfb2bd6513cf2de3a5870399d) | Original | `labelled_storage_callback_vec(s, handler)` |
| C | 0.5.1 | Subtotal | `storage_callback_vec(s, handler)` |
| D | develop | Subtotal | `labelled_storage_callback_vec(s, handler)` |

Each pair in the [tables](tables.md) compares its second client to its
first. AB preserves the release comparison. CD migrates an existing
subtotal. AC and BD change only the subscriber within each release. AD
compares migrating and adopting the subtotal together against the original
0.5.1 caller.

## Linked code and checks

In the [linked callbacks](results/provenance.json), both original paths
multiply and add to context offset 24 per row. With text and without,
those adds are at `0x1d65` and `0x1d87` on A, and `0x1d75` and
`0x1d97` on B. C and D add to `%r14` instead. They update offset 24
once at `0x1d96` and `0x1da6`, respectively. All four test the label
pointer, call the respective string length function when present and
advance 40 bytes. Within each client the callback bytes at both matched
positions agree with its normal link after masking the length call's
displacement. Moving a function start does not make different loops
identical. The subtotal also changes register use and branch locations.

The fresh Ubuntu Rust 1.93.1 builds have SHA-256 prefixes
`d97fcaf464fc` and `93f09e4aa0a5` for the two libraries. They differ
from the [earlier builds](../batches/results/provenance.json). The
original callbacks, successful exported entry paths, GOT slots and Rust
dispatch match the earlier instructions and positions. References in the
error paths differ. Dispatch still uses the same 24 bytes at `0xa870` and
`0x61490`. Each launch uses one library.

The [audit](audit.c) invokes each subscriber twice per input without
resetting the context between calls. Starting at 37, the unlabelled
calls give 2,349 then 4,661. The labelled calls give 4,117 then 8,197.
After destroying the first store, the same handler sees two empty
deliveries and then two mixed deliveries worth 99 each. The strictly
ordered contributions make the weighted totals sensitive to permutations.
The audit checks the sum, delivery count and absence of early drops
after every call, then one drop on handler release.

Both generated header and wrapper pairs and all six develop snapshots
matched. All 27 release library tests passed. The 12 optimized clients
and four audit executables passed. C ASan/UBSan with leak detection ran
against release Rust. Separate Valgrind checks found zero errors, with
balanced allocations and frees. The audits had 87 allocations on 0.5.1
and 85 on develop. The benchmark smoke tests had 89 and 85. Dispatch
counts use two separate processes per client and label setting per
series, each with a positive allocation probe, 100 warmups and 1,000
counted calls.

## Measurement

The [runner](subtotal.py) reuses the [paired build](../batches/README.md)
and [shipped protocol](../README.md#timing-protocol). Both libraries use
clean Git archives, default features, locked dependencies and release
opt-level 3 for the generator and library. Clients use GCC 15.2 with
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, `-DLEGACY` only for
0.5.1 and the normal `-I. -L. -lperftest_c -Wl,-rpath,$ORIGIN -ldl`
link. The only placement overrides use the existing
[placement header](../../storage/callbacks/placement.h) in separate
control executables. They put all four callback starts at offset 48
or all at 0 modulo 64. The entry points and libraries stay fixed.

All variants on a release use that build's header and shared library.
The runner hashes the files reported by `dladdr` before each series and
checks loaded file identity for every launch. It verifies frozen
artifacts before and after each series. [Provenance](results/provenance.json)
records tool versions, pins, flags, hashes, host counters and linked
instructions. Fresh library hashes can vary with embedded build paths.

Each process seeds 16 IDs from 7 to 22 with either null labels or
`hello, row 00` on every row. It writes a shared slice, registers
the handler once and drops caller-owned inputs before dispatch. After 100 warmups,
each process doubles calls until reaching 50 ms, then times twice that
many calls. Each timed sequence resets the sum and delivery count once.
Setup, checks, release and allocation counts stay outside timing.

Each series covers one position. Seed the random generator once with
989 and shuffle the two label cases in each of 16 rounds. For each case
launch ABCDDCBA in even rounds from zero and DCBAABCD in odd rounds.
Reading only the two clients of
any reported pair gives eight ABBA and eight BAAB rounds. Every client
has the same mean slot. Comparisons share observations, so they cannot
serve as independent repeats.

Per round, divide each process time by calls, take the mean of each
client's two values and report 100 × (second client / first client − 1).
The tables give median wall time per batch over 32 launches per client,
paired wall quartiles, launch order medians and the paired thread CPU
median. Noise is the inclusive p90 of 32 same-client absolute changes
in wall time, 100 × |later / earlier − 1|. A direction requires at least
14 of 16 rounds agreeing with the median and its magnitude exceeding noise
in **both quiet series**. An open result can hide a smaller change.

The runner waits for five seconds with both siblings at least 90% idle
and checks for Java and build processes before starting. The host table
includes the count launches. As in the paired comparison, a series
qualifies with at most 10% sibling activity and at most 1% inclusive p90
off CPU for **each** client and label setting. Off CPU is
100 × (1 − thread / wall). Keep busy series and append a full repeat at
the affected position using the same binaries.

## Reproduce

From the repository root with both source commits available, replay the
new and preceding archives without rebuilding.

```sh
set -eo pipefail
s=examples/bench-c-collections/shipped
python3 -B "$s/subtotal/tables.py" | diff -u "$s/subtotal/tables.md" -
python3 -B "$s/batches/replay.py" | diff -u "$s/batches/tables.md" -
python3 -B "$s/slots/forwarding/compare_calls.py" | diff -u "$s/slots/forwarding/tables.md" -
python3 -B "$s/repeat_offsets.py"
```

For fresh timings use x86-64 glibc Linux, Git, Python 3.10+, patch, tar,
binutils, Rust and Cargo 1.93.1, GCC with sanitizers and Valgrind. Choose
a quiet physical core and give JNI first use. Omit `--offline` if locked
crates need fetching. Check the host table before interpreting the results.

```sh
set -e
s=examples/bench-c-collections/shipped
out=$(mktemp -d)
export CARGO_BUILD_JOBS=3
python3 -B "$s/batches/batches.py" --build "$out" --offline
python3 -B "$s/subtotal/subtotal.py" "$out"
(
    cd "$out/callbacks/develop/source"
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)
cpu=3
for series in 1 2; do
    for position in normal 48 0; do
        python3 -B "$s/subtotal/subtotal.py" "$out" --measure "$position" --cpu "$cpu"
    done
done
python3 -B "$s/subtotal/tables.py" "$out/results"
```

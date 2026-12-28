# Why two release builds disagree on C slice writes

A C caller can keep 16 unlabelled rows and store independent copies.
In the first upstream build with the review's writer positions,
`storage_put_slice(s, rows, 16)` took 48.29 ns on 0.5.1. The migrated call
`labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, 16})`
took 51.45 ns. With the same upstream compiler and longer build paths,
the medians went from 51.06 to 42.08 ns.

**The whole-call regression is reproducible and depends on the link.**
The faster build does not establish recovery. This study leaves the
shipped implementation, error boundary and ABI unchanged.

The [same-directory follow-up](upgrade/README.md) rebuilds both
releases at each of the four upstream source lengths. It also compares
the original unequal lengths using those same binaries.

## Normal links

A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [reviewed develop](https://github.com/milyin/prebindgen/commit/2d3c591fdfcca05bdeabc19e064c27f67738f98f).
Positions are A/B writer addresses modulo 64. Measurements show
series 1 / series 2. Positive means slower on B. Agreement and noise
refer to the unlabelled case. Both series cleared the rule for all
three unlabelled comparisons, with both orders and thread time agreeing.
No labelled comparison cleared twice.

| Rust distribution and link | Start | Null change | Agree out of 16 | Repeat p90 | Text change |
|---|---|---:|---:|---:|---:|
| [Upstream, short root](results/pins/normal) | 16/48 | +6.94 / +7.01% | 16 / 15 | 6.42 / 2.93% | +0.64 / +0.85% |
| [Ubuntu](results/ubuntu/normal) | 32/0 | −16.48 / −15.97% | 16 / 16 | 8.70 / 5.33% | −0.92 / −1.52% |
| [Upstream, longer root](results/upstream/normal) | 32/0 | −17.96 / −17.03% | 16 / 16 | 2.98 / 6.48% | −0.78 / −1.13% |

The [review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
replays at +9.84%, +8.98% and +10.08% with repeat p90 of 2.36%,
15.53% and 5.95%. Series 1 and 3 cleared. The [earlier Ubuntu
archive](../../slots/forwarding) replays at −17.12% and −17.34%
in series 4 and 5. That archive used an earlier develop commit
(`bde263d67858c791d69845c856d275720c21caf5`). Its driver, generated
labelled Rust wrapper and storage source are unchanged at B.
The new builds reproduce the directions and writer positions.
Their library hashes differ from both earlier publications. The original
build directory names and complete environments are unknown.

### What changed on disk

Both upstream builds use rustc 1.93.1, Cargo 1.93.1, bundled LLD
21.1.8 and the same dependency cache. Shortening both source roots
by 14 bytes changed the addresses without adding any link flags.
The legacy library contains its source root once, develop six times.
In the short build, `.rodata` shrank by 16 and 80 bytes respectively.
The wrapper and writer moved by those amounts. This gives a way to
observe both directions with one toolchain. Other code moved too.
Preliminary directory moves on cached builds also shifted code,
but retained some old paths. Only fresh archives entered timing.
These results cannot identify the original directories or a particular
filename responsible for the historical difference.

| Build and linked trace | A wrapper → writer | B wrapper → writer | Source bytes A/B | .rodata bytes A/B |
|---|---|---|---|---|
| [Upstream short](results/pins/trace.json) | 0x14550 → 0x14b10 | 0x74770 → 0x8a730 | 105/106 | 18128/31920 |
| [Ubuntu](results/ubuntu/trace.json) | 0x9d60 → 0xa320 | 0x4e5f0 → 0x60f40 | 117/118 | 23048/37920 |
| [Upstream longer](results/upstream/trace.json) | 0x14560 → 0x14b20 | 0x747c0 → 0x8a780 | 119/120 | 18144/32000 |

The Ubuntu pair uses the source-tarball builds of the same Rust and
Cargo versions with GNU ld.bfd 2.46. The writer addresses match the
earlier Ubuntu archive. The develop wrapper address here is the
**slice** wrapper. The earlier table's entry column concerns a
single-row write. On the C side, the two upstream builds have identical
executables per ABI. Ubuntu's executable hashes differ but each
`.text` section matches its upstream counterpart byte for byte.

## Following the call

[driver.c](../../driver.c#L150-L152) seeds storage and reuses the caller's
array. Both x86-64 loops pass handle, data and length in RDI, RSI and
RDX. At 0x24d3 legacy calls through its GOT after computing the inline
array address with LEA. At 0x2231 develop uses a hoisted pointer.
The [legacy wrapper](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/generated/perftest.rs#L706-L727)
checks the handle and handles null data. The [develop wrapper](../../../../perftest-c/generated/labelled.rs#L1133-L1174)
saves three registers and selects a dangling pointer for a null empty
view. Its panic boundary remains. Both loan the rows directly.

Both Rust writers [clone then replace](../../../../perftest-flat/src/labelled_storage.rs#L52-L54).
The allocation at +0x46 requests 40 bytes per row. A null label takes
the branch at +0xde back to +0x70. A present label needs a box and a
String clone at +0x110. The old-owner loop skips null labels at +0x1b0
and frees the old allocation at +0x1e1 when capacity is nonzero.

[diagnostics.py](diagnostics.py) resolves the C import, wrapper GOT slot,
writer and referenced call targets from the linked ELF files. It retains
registers and branch distances, zeroing only disp32 for RIP-relative
references and external direct calls. The 604-byte normalized writers
match across ABIs within each distribution. Across distributions one
opcode byte differs at +0x17e. LLD loads the deallocator via the GOT
(`4c 8b 2d`), GNU ld computes its address with LEA (`4c 8d 2d`).
The primary hashes preserve this difference. The secondary `common`
hash substitutes just that byte to check the rest. The targets include
the allocation shim, allocator, String clone, deallocator, failure
handlers, type-specific vector drop and unwind resume. The traces
do not establish identical implementations behind those targets.

## Separate placement and forwarding checks

**Placement matters even without either generated wrapper.** On
upstream Rust, moving the develop writer alone from 32 to 0 with
its generated entry fixed reduced time by 15.97% and 16.56%.
Bypassing both wrappers gave a 15.87% and 16.22% gain across ABIs
at 32/0 and an 18.70% and 17.45% loss at 0/32. All three comparisons
cleared twice. The generated 32/0 comparison missed in the second
series (−16.47% against 28.03% repeat p90). The swapped generated
comparison cleared both times.

| A/B writer positions | Upstream generated | Upstream direct | Ubuntu generated | Ubuntu direct |
|---|---:|---:|---:|---:|
| 16/48 | +4.85 / +5.53 | +5.93 / +6.23 | — | — |
| 48/16 | −7.42 / −7.46 | −5.77 / −5.87 | — | — |
| 32/0 | −15.96 / −16.47 | −15.87 / −16.22 | −16.58 / −16.03 | −17.32 / −16.94 |
| 0/32 | +20.08 / +19.79 | +18.70 / +17.45 | +15.72 / +18.56 | +16.98 / +19.44 |

Values are paired percentages by series. On Ubuntu both direct
orders and the swapped generated order cleared twice. Generated
32/0 cleared only once (20.89% repeat p90 in the second series).

At **16/48** the generated
comparison cleared only in series 2, as did 48/16. Matching at 16
gave −1.22% and −1.06%, matching at 48 gave −1.64% and −1.45%.
No matched comparison or within-library bypass cleared twice.
On develop at 48 the direct entry changed the median by −1.35% and
−1.39%, both below repeat noise. That leaves a smaller forwarding
cost unresolved.

The 16/48 medians are consistent with placement contributing to
the review loss, but its precise share remains open. There is no
repeatable extra conversion cost here to remove safely. Forcing a
position could move the loss to a different build. Any proposed
correction still needs to beat the unchanged implementation on
ordinary links across layouts while preserving independent copies
and prior-owner cleanup.

[link.py](link.py) adapts the [earlier controls](../placement) and
[direct-call comparison](../../slots/forwarding). Disposable copies add
a valid-input-only C entry with the corresponding pointer/length or
view ABI. It pushes RAX, calls through the same GOT slot as the
generated entry, pops and returns. Its caller compiles the original
driver with the slice symbol renamed. Within each ABI the call
instruction stays at the same address and the loop matches after
masking that call displacement. Both entries have offset zero, 64
bytes apart. The generated caller is copied unchanged. Relinking
the same objects moves only the writer within a fixed-size region.
Each source is restored and the ordinary rebuild must reproduce
the original library byte for byte.

The probes change the surrounding link and the direct call changes
stack use, pointer handling and panic handling together. Comparing
direct against generated within one library bounds what can be inferred
about forwarding. Comparing across ABIs also includes the two C loops.
The probes cannot identify the hardware mechanism, measure an isolated
panic cost or predict another machine's layout.

## Checks and replay

[Raw samples, counts, host ticks, hashes and build profiles](results)
cover every timing attempt. [The complete tables](tables.md) include
both orders and thread CPU. On CPU 3 of an i7-7700K each normal
series shuffles the two label settings with seed 989 over 16 rounds
of ABBA/BAAB. Each launch checks the loaded library with `dladdr`.
The nominal 100 ms driver doubles calls during calibration and times
twice the final calibration count. Diagnostics visit legacy then
develop, offsets in command order, generated then direct, followed by
the reverse sequence. Odd rounds reverse the initial order. Extracting
any listed pair gives the same balanced design. Pairs share samples.

A and B are median wall ns per call across launches. Each round uses
the mean of each side's two per-call times, then 100 × (B/A − 1).
The [rule](../../README.md#timing-protocol) requires at least 14 agreeing
rounds and a median magnitude above the inclusive p90 of the 32
absolute same-build percentage changes, in each of two series with
the same sign. A single “yes” applies to that series only. CPU repeats
the calculation on thread times. Off CPU is the p90 of 100 ×
(1 − thread/wall). Host CSVs give UTC, load averages and total and
idle plus I/O wait ticks for the measured CPU and its sibling.
Sibling activity was 0.67–3.81% during normal series and 0.75–4.20%
during controls. All 2,304 timing launches and 72 counter rows are
included, even where individual repeat differences were large.

Two counter processes per case per series on all six normal libraries
measured 0, 1 and 33 allocations and frees for empty, null and text
writes (0, 640 and 1232 bytes, no reallocations). Separate optimized
and ASan/UBSan C clients with leak detection passed against ordinary
release Rust. The driver releases input before checking independent
ordered snapshots and exercises take, reads and empty replacement.
[The mixed client](../placement/mixed.c) also checks absent, empty and
nonempty labels after repeated replacement, clearing and destruction.
The callback clients passed separately. There is no shared or JNI change.

Run here from a checkout with both Git objects available. Replay needs
Python 3 with assertions. The review replay also needs GitHub read access.

```sh
python3 -B replay.py | diff -u tables.md -
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B replay.py --review
python3 -B ../../slots/forwarding/compare_calls.py | diff -u ../../slots/forwarding/tables.md -
python3 -B ../placement/placement.py
```

### Collect another run

Use an empty scratch area on x86-64 Linux. Set `ROOT` to its absolute
name and `UP` and `DIST` to the bin directories of the two Rust
installations. For the recorded layout, the resolved scratch root
was 86 bytes long, the Cargo cache root 92. Layout may vary on
another rebuild. Record actual positions from the traces before
comparing. The archived replay expects the six specified control
offsets across the two toolchains.

The upstream distribution was the 1.93.1 x86_64-unknown-linux-gnu
release (rustc 01f6ddf75, Cargo 083ac5135). Ubuntu used rustc-1.93
and cargo-1.93 version 1.93.1+dfsg-0ubuntu6. If using extracted
Ubuntu packages, supply their library directory as `DIST_LIB`.
Use GCC 15.2, binutils 2.46, glibc 2.43 and Python 3.14.
Each build uses Git archives, the shipped legacy lock and
[adjusted develop lock](../../measure.py), release mode, `--locked`
and `--config profile.release.build-override.opt-level=3`.
Both profiles must report opt-level 3. The first build populates the
cache. Keep the same cache for all builds.

```sh
set -eu
export CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
(
  export PATH="$UP:$PATH"
  python3 -B study.py build "$ROOT/upstream"
  python3 -B study.py short "$ROOT/pins" --offline
  python3 -B study.py prepare "$ROOT/upstream"
  python3 -B study.py prepare "$ROOT/pins"
  python3 -B diagnostics.py "$ROOT/pins"
  python3 -B diagnostics.py "$ROOT/upstream" 16 48 32 0
)
(
  export PATH="$DIST:$PATH"
  if [ -n "${DIST_LIB:-}" ]; then export LD_LIBRARY_PATH="$DIST_LIB"; fi
  python3 -B study.py build "$ROOT/ubuntu" --offline
  python3 -B study.py prepare "$ROOT/ubuntu"
  python3 -B diagnostics.py "$ROOT/ubuntu" 32 0
)
for series in 1 2; do
  for pair in pins ubuntu upstream; do
    python3 -B study.py normal "$ROOT/$pair" --cpu 3
  done
done
for series in 1 2; do
  for pair in upstream ubuntu; do
    python3 -B study.py probe "$ROOT/$pair" --cpu 3
  done
done
mkdir "$ROOT/archive"
for pair in pins ubuntu upstream; do
  cp -R "$ROOT/$pair/results" "$ROOT/archive/$pair"
done
python3 -B replay.py "$ROOT/archive"
```

[The client builder](../../measure.py) uses the matching header and
`cc -std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, adding `-DLEGACY`
on A. It links `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
The driver arguments are `3 16 0 100` and `3 16 1 100`.
Only the counters add `-DCOUNT` and `counter.c`. Only the sanitizer
clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`.
The harness checks the generated files against Git, library identity
on each timing and counting launch, and artifact hashes before and
after every series. Use `diagnostics.py --inspect-only` with the same
arguments to recheck existing links without relinking.

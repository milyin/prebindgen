# Which getter hint affects mixed Kotlin storage calls?

**The single-row hint consistently helped Kotlin callers read the first
unlabelled row. Neither hint consistently slowed down a vector read or
text replacement under the fixed decision rule.** With the vector hint
already present, adding the single-row hint took `storageGet(s, onError)`
from 156.49 to 153.69 ns per call in the first series. With the vector
hint absent the same change took it from 156.61 to 153.71 ns.

Small losses remain plausible. The vector hint tended to slow
`storageGetVec(s, onError)` with 16 unlabelled rows. For
`storagePutByTake(s, seed, onError)` with text, both hints together met
the loss rule only after dropping the first two batches. These runs
provide no basis to remove a shared hint. Production sources are unchanged.

## Paired changes

Each cell gives the two series in percent. Positive means the second
build took longer. **Bold** marks a gain or loss by the fixed rule.
[All cases and both windows](tables.md) include order splits, intervals,
same-build variation and raw batches.

| Change | Batches | Vector, null | Take, text | Single, null |
| --- | --- | ---: | ---: | ---: |
| Neither → vector (BV) | 1–9 | +2.97 / +0.80 | +0.04 / +1.50 | −0.14 / +0.09 |
| Single → both (SD) | 1–9 | +3.62 / +0.93 | +0.36 / −0.78 | +0.09 / −0.43 |
| Neither → single (BS) | 1–9 | +0.15 / +0.04 | +1.57 / +1.32 | **−1.62 / −1.85** |
| Vector → both (VD) | 1–9 | −1.62 / −1.01 | +0.47 / +0.86 | **−1.82 / −2.27** |
| Neither → both (BD) | 1–9 | +2.84 / +1.46 | +1.21 / +2.30 | **−3.10 / −2.10** |
| Neither → vector (BV) | 3–9 | +3.21 / +0.80 | +0.25 / +1.50 | −0.20 / +0.09 |
| Single → both (SD) | 3–9 | +3.31 / +0.77 | +0.36 / −0.59 | +0.21 / −0.20 |
| Neither → single (BS) | 3–9 | −0.14 / +1.03 | +1.57 / +0.79 | **−1.82 / −1.58** |
| Vector → both (VD) | 3–9 | −1.03 / −1.07 | +1.02 / +0.78 | **−2.05 / −2.31** |
| Neither → both (BD) | 3–9 | +2.93 / +1.01 | **+1.18 / +1.81** | **−2.95 / −1.90** |

**Vector reads.** Adding the vector hint cost time in 24 of 32 rounds
without the single hint and 26 with it over all nine batches. Without
the single hint, the second interval spanned zero (−0.66% to +4.02%).
With it, both intervals were positive but the second series split by
order (−0.55% AB, +1.59% BA). Median same-build variation was 1.62–2.94%
across those comparisons. The second interval crossed zero in each
comparison over batches 3–9. No vector case met the loss or gain rule
in the hint comparisons.

**Text replacement.** Adding the single hint gave higher medians in both
settings, with positive order medians in both series. At least one
interval still spanned zero in each comparison and window. Adding the
vector hint gave mixed directions with the single hint present. With
both hints versus neither, 27 of 32 rounds were slower in each window.
The first interval across all batches reached −0.01%. For batches 3–9 the two
intervals were +0.20% to +3.07% and +0.95% to +3.62%.

**Controls.** The single hint improved unlabelled single reads in 29
of 32 rounds without the vector hint and 30 with it over all batches.
Adding the vector hint left that read unresolved in both settings.
The unlabelled item callback slowed by 1.16% and 1.21% in SD and also
met the loss rule over batches 3–9. It stayed unresolved in BV.
Unlabelled slice writes improved in BS and BV in both windows but
met the loss rule in SD and the gain rule in BD only over batches
1–9. Unlabelled batch delivery met the gain rule in BS and the loss
rule in SD only over batches 3–9. No other control met either rule.

**Separate release comparison (AD).** Unchanged develop beat 0.5.1 in
all 32 rounds of every case in both windows. Over all batches,
unlabelled vector reads improved by 81.36% and 80.99% and text
replacement by 56.49% and 56.23%. In the first series the medians went
from 2959.11 to 551.68 ns and 364.09 to 158.21 ns respectively. This
comparison includes all intervening changes.

**Why attribution is limited.** The [first](../../tables.md),
[second](../tables.md) and [third](../item/tables.md) mixed studies
compared separate revisions across the getter merge. Replaying them
gave 30, 25 and 26 slower rounds for unlabelled vector reads and 30,
7 and 29 for text replacement. Here BD gave 23 and 27 with a single
jar and fixed source revision. The results describe one mixed caller,
one host and one linked library per build. Code positions change even
for operations that call neither getter. Layout, JVM history and host
variation could contribute. These comparisons cannot separate them,
prove equivalence, or predict C performance.

## What changed in the linked code

Each hint inlined its getter into the JNI entry in both settings of the
other hint. The following are hexadecimal start addresses in the linked
libraries and decimal symbol sizes in bytes. [Full listing](entries.txt)
includes the callbacks, slice put, release build and selected call sites.

| Hints | JNI single | JNI vector | Vec clone | JNI take | Rust take |
| --- | --- | --- | --- | --- | --- |
| Neither (B) | 26ec0 / 898 | 27250 / 3289 | 35ae0 / 499 | 28c60 / 652 | 36730 / 273 |
| Single (S) | 26d00 / 960 | 270c0 / 3289 | 35860 / 499 | 28ad0 / 652 | 361a0 / 273 |
| Vector (V) | 26d60 / 898 | 270f0 / 3334 | 348a0 / 499 | 28b30 / 652 | 362b0 / 273 |
| Both (D) | 26ce0 / 960 | 270a0 / 3334 | 34850 / 499 | 28ae0 / 652 | 36450 / 273 |

* Without the single hint, the JNI entry calls a 221-byte getter at
  offset 0x36. With the hint the separate getter disappears. The JNI
  entry checks the length at offset 0x10 in the storage object and loads
  the first row's fields, including the optional label at offset 0x20.
* Without the vector hint the JNI entry calls a 38-byte getter at
  offset 0x40. That getter checks the length and calls the 499-byte
  `Vec::clone` at offset 0xb. With the hint the JNI entry checks the
  length itself and calls the same size clone at offset 0x4b. The clone
  remains out of line. The JNI entry grows by 45 bytes.
* Take always calls the Rust replacement function at offset 0x15f.
  Neither function calls either getter. Both keep the same instruction
  patterns across the four builds. The two callback entries and slice
  put also keep their sizes and patterns. All 33 JNI exports move
  relative to unchanged develop in each diagnostic build. Only the
  entries for getters with a removed hint change size.

[entries.py](entries.py) combines `nm -SC`, `objdump -dC --no-show-raw-insn`
and `readelf -rW` to resolve direct calls and jumps and those through
RIP-relative slots with relative relocations. It lists edges only among
the selected symbols. Register-indirect calls are unresolved. The shape
column gives the first 12 hex digits of SHA-256 over instruction offsets
and disassembly after removing RIP-relative displacements and replacing
branch destinations with local offsets or an external marker. Matching
patterns can hide different destinations, data and alignment. The
addresses describe link-time positions. Runtime placement can differ.

## Builds and checks

[Preparation](prepare.sh) used fresh Git archives at a common build path,
moving each completed tree aside before the next build. The four develop
archives came from [70a47ccb](https://github.com/milyin/prebindgen/commit/70a47ccb21a3226fd21c1a6259257b0913fd8bda).
D is unchanged. The only diagnostic edits were deletions of `#[inline]`
from the [labelled fixture](https://github.com/milyin/prebindgen/blob/70a47ccb21a3226fd21c1a6259257b0913fd8bda/examples/perftest-flat/src/labelled_storage.rs#L56-L89)
at line 86 for S, 57 for V and both for B. We compared the trees before
compilation, excluding Cargo.lock and target, and checked the lock
separately. A is [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).

Each build used `CARGO_INCREMENTAL=0 cargo build --locked --offline --release -p perftest-kotlin`
with the [previous locks](../../prepare.sh) and default profiles.
[Checks](check.sh) matched generated Rust and Kotlin against their
snapshots. All four develop builds matched the same generated tree and
library loader. We compiled the [unchanged caller](../../../Bench.kt)
once per API and copied the develop jar to S, V and D. Both jar hashes
matched the [original mixed study](../../sha256.txt). Record size,
alignment and field offsets were 40, 8 and (0, 8, 16, 24, 32) on all five.
[Hashes](sha256.txt) cover locks, develop fixtures, jars and native libraries.

With `-Xcheck:jni`, the caller checked empty results, both label states,
replacement, repeated ordered reads and callbacks, clearing, reuse and
closure. [Snapshots](../../Snapshots.kt) checked independent copies in
both orders with null, empty, accented and ordinary text, retaining old
rows across replacement and close. [Recovery](../../../layout/Recovery.kt)
verified continued delivery after two expected throws, reuse of the
handler, readback and closure. All five passed. D also passed the
[shipped storage tests](../../../integrated/check.sh). Closed flags check
visible release. We did not measure native allocations.

## Timing and analysis

[measure.sh](measure.sh) uses the [shared runner](../compare.sh) and
[fixed protocol](../../../README.md#protocol-fixed-before-timing).
Pairs ran sequentially in the order SD, VD, BD, BS, BV, AD. In each CSV
**A means the first build in the pair and B the second**. For example,
in SD, A is single only and B is unchanged develop. We checked frozen
hashes before and after each complete comparison, with the timed jars and libraries
also checked every round. Checked JNI ran separately before timing.

Each pair had two 16-round series of fresh JVMs, alternating ABBA and
BAAB, starting in opposite orders. Each launch used the following flags.

```sh
taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
  -Xbatch -Djava.library.path=target/release -jar bench.jar time
```

Ten warmup passes preceded nine measured passes, alternating null-first
and text-first. Each label ran take, get and retained item delivery
(16,000 calls each), then slice put, vector get and retained batch delivery
(1,000 calls each with 16 rows). [measure.py](../../../measure.py) checks
order, counts and the final sink of 52,288,000.

For each case use the median ns per call per JVM, average the two adjacent
log(B/A) ratios in each round and transform the median and sorted ranks
4 and 13 of the 16 scores back to percentages. A loss requires both
series' intervals above zero and positive medians for both launch orders
in each series. A gain requires the reverse. Batches 3–9 reuse the same
launches. Under independent rounds with a common continuous median,
coverage is 97.87% per series, at least 95% jointly for the two series of
one case. Host effects can correlate rounds. There is no simultaneous
claim across cases or comparisons.

## Host activity and retries

The host ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K
(four physical cores, eight logical CPUs) on 2026-12-28 UTC. Before
each comparison we waited for builds and JVMs to stop and checked for
at least 80% idle overall, on CPU 4 and on its sibling CPU 0 over 15
seconds. The [sampler](../../../layout/isolation/load.sh) on CPU 2
recorded load, process counts and CPU ticks about every two seconds.
Sampling can miss brief interference.

The six quiet comparisons cover 768 fresh timed JVMs and 82,944 batch
totals. None of their 550 [host samples](tables.md#host-activity) showed
a competing build or second JVM. We kept every round and outlier.
Even in VD one text replacement repeat differed by 111%.

We repeated whole comparisons when a sample showed contention, keeping
both series of each affected attempt separate. The first three SD
attempts had 119/145, 86/143 and 5/92 busy samples. The first BD attempt
had 80/94 and the first complete AD attempt had 2/94. [Tables](tables.md)
include these attempts after the six quiet comparisons.
The [partial release run](AD-partial.csv) contains
93 launches and [its own samples](AD-partial-load.csv). We excluded
that incomplete schedule from all estimates and ran AD from the start.
All attempts used the same frozen files.

## Reproduce

From the repository root, replay all complete comparisons, print pair and round
scores for both windows, and check the three previous studies.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/getters/isolation/hints
bash "$here/tables.sh" | diff -u "$here/tables.md" -
bash "$here/tables.sh" --pairs
for study in getters getters/isolation getters/isolation/item; do
    bash "$bench/$study/tables.sh" | diff -u "$bench/$study/tables.md" -
done
```

For fresh timings use an empty destination, both Git pins, cached Cargo
dependencies and a quiet host with the same CPU topology. We used Rust
and Cargo 1.93.0 (x86_64-unknown-linux-gnu, LLVM 21.1.8), Kotlin/JVM
2.1.0, Temurin 17.0.21.1+2, GNU binutils 2.46, Python 3.14.9 and Git
2.53.0. Native hashes and addresses can vary on rebuild.

```bash
out=target/hints
LC_ALL=C bash "$here/prepare.sh" "$out"
bash "$here/check.sh" "$out"
python3 -B "$here/entries.py" "$out" > "$out/entries.txt"
for pair in SD VD BD BS BV AD; do
    mpstat -P ALL 1 15
    # Proceed after the quiet check described above.
    bash "$here/measure.sh" "$out" "$pair"
done
(cd "$out" && sha256sum -c sha256.txt)
```

Each pair directory supplies `results.csv` and `mixed-load.csv`, saved
here as `PAIR.csv` and `PAIR-load.csv`. To replay fresh results with the
same tables, copy those files under these names into a scratch checkout
of this study and run `bash "$here/tables.sh"`. The separately labelled
historical retries remain in the output. To repeat a comparison, move
the whole pair directory aside before running the same command again.
For each contended attempt we appended a number to the pair name, for
example `SD-1.csv` and `SD-1-load.csv`.

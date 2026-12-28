# Kotlin vector reads and row replacement after getter inlining

**Neither earlier loss repeated on fresh builds.** With the same Kotlin
call `storageGetVec(s, onError)`, reading 16 unlabelled rows in the first
mixed series went from 563 to 565 ns, compared with 546 to 559 ns
[previously](../README.md). Replacing a text row with
`storagePutByTake(s, seed, onError)` went from 156 to 154 ns. Neither
operation showed a conclusive change against preceding develop in the
mixed caller or on its own. The data cannot establish that either loss
depends on the mixed workload.

The [tables](tables.md) give the intervals, launch orders and repeats
for each case. Below are paired changes in time per call against
preceding develop for series one / two. Positive means slower after
the merge. The earlier mixed results were losses. All the new entries
in this table are unresolved.

| Operation | Batches | Earlier mixed | Fresh mixed | Isolated |
| --- | --- | ---: | ---: | ---: |
| 16 unlabelled rows | 1–9 | +2.16% / +2.33% | +0.80% / +1.72% | +0.63% / +0.20% |
| | 3–9 | +1.94% / +2.48% | +0.56% / +1.90% | +0.60% / +0.11% |
| Replace one text row | 1–9 | +3.39% / +3.29% | −1.12% / −0.49% | −1.10% / −2.20% |
| | 3–9 | +3.43% / +3.30% | −0.99% / −0.68% | −1.61% / −2.23% |

**Mixed calls.** The unlabelled vector took longer in 25/32 rounds
and in both orders of each series. The first interval still spanned zero
(−0.11% to +1.37%). The second was +0.58% to +5.57%. For text replacement
only 7/32 rounds were slower. Both orders leaned faster in each series
but the second interval reached +0.17%. The earlier measurement had
30/32 slower rounds for each operation. Neither loss repeated under
the fixed rule in the fresh mixed run, including batches 3–9.

**Isolated calls.** The unlabelled vector was slower in 20/32 rounds
and leaned slower in both orders, but both intervals crossed zero
(−1.02% to +1.63% and −1.04% to +1.43%). A small loss remains possible.
Text replacement was slower in 9/32 rounds and leaned faster in both
orders. The upper bounds were +1.64% and −0.10%. With batches 3–9
even the second interval crossed zero. Median
same-build variation for text replacement was 1.66–2.30%, with one repeat
at 63.55%. The text vector and unlabelled replacement were unresolved
in both windows too.

**Against 0.5.1**, every isolated case was faster in all 32 rounds and
met the gain rule in both windows. Across the two series, reading
16 rows took 55% less time without labels and 31–32% less with text.
Replacing one row took 21% less time without a label and 59–60% less
with text. The size of the vector gain varies with workload. For example,
the merged build took about 1.23 µs to read 16 unlabelled rows alone
and 0.56 µs in the mixed comparison. The [earlier mixed comparison
with 0.5.1](../tables.md) found about an 81% saving on that call.

**Other mixed calls.** One control merits a separate check. Delivering
an unlabelled row through a retained item callback took 2.20% and 2.44%
longer, with 29/32 slower rounds. Both orders and the late window
(+1.81% and +2.56%) agree. The [earlier run](../tables.md) left it
unresolved. The unlabelled first-row read gained 3.50% in both series.
The other ten cases were unresolved in both windows.

## Builds and checks

We used [the original preparation](../prepare.sh) with `--isolation`,
three fresh Git archives and independent release directories. Letters in
the [hash list](sha256.txt) and [JNI exports](entries.txt) identify the
builds. In the [tables](tables.md) and timing CSVs, A always means the
control and B always means the merge.

| Build | Pin | Role |
| --- | --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | Release control for isolated calls |
| B | [Preceding develop](https://github.com/milyin/prebindgen/tree/143900b0892b094a8ea0fa462e06de15a88e7827) | Direct control for all three workloads |
| D | [Getter merge](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f) | Candidate throughout |

Each used `CARGO_INCREMENTAL=0 cargo build --locked --offline --release -p perftest-kotlin`
with default profiles. The [release lock](../../A.lock.snapshot) and
[develop lock](../../B.lock.snapshot) with the same extra local dependency
of `example-cbindgen` on `prebindgen-declarations` matched the previous
hashes. Generated Rust and Kotlin matched Git for each build. The develop
builds had identical generated trees and byte-identical benchmark jars. The [record
layouts](../layout.csv) matched the earlier run. Native hashes changed
on rebuild.

The [release vector](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/src/generated_bindings.rs#L5271-L5430)
folds rows through JNI. The [develop vector](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-kotlin/generated/bindings.rs#L930-L1030)
packs them for Kotlin to decode. Both [release](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/src/generated_bindings.rs#L5607-L5717)
and [develop](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-kotlin/generated/bindings.rs#L394-L458)
reconstruct the optional boxed label for take. The [Rust replacement](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-flat/src/labelled_storage.rs#L30-L35)
calls neither getter. Between B and D the vector entry grew from 0xcd9
to 0xd06 bytes. Take stayed at 0x28c bytes and moved from 0x28dd0 to
0x28c50. Size alone cannot establish identical instructions or explain
timings. The generated JNI sources are identical between B and D.
The only changes in the two fixtures, JNI generator and JNI runtime
were the two getter inline hints in the shared Rust fixture.

Separate `-Xcheck:jni` launches on all builds checked absence, repeated
replacement and readback with the same unchanged input, ordered mixed
labels and clear. [Independent snapshots](../Snapshots.kt) survived
replacement, reverse refill and storage closure. [Recovery](../../layout/Recovery.kt)
verified complete delivery and readback after two intentional callback
failures. The merge also passed the [shipped checks](../../integrated/check.sh).
Closed flags check visible release only. No allocations were counted.

## Workloads

* The [mixed loop](../../Bench.kt) still times take, get, item callback,
  slice put, vector get and batch callback for each label. Its sink is
  52,288,000. Only the two develop builds ran this comparison.
* [Vector only](../../layout/isolation/Isolated.kt) seeds two stores once
  with 16 rows each. Each batch adds the sizes of 1,000 returned lists
  to a sink, which must reach 608,000 over all passes.
* [Take only](Take.kt) reuses the same two payloads as mixed, one per
  label. Each batch seeds the store once, times 16,000 replacements,
  then checks the first row against the seed. Only the replacements are
  timed. These return Unit and the sink is zero.

All workloads use null and `"hello, payload"`, alternating which goes
first each pass, starting with null. Ten warmups precede nine measured
passes per JVM. The [runner](measure.sh) runs each comparison separately
with the [fixed protocol](../../README.md#protocol-fixed-before-timing).
It checks the frozen files between comparisons. [measure.py](../../measure.py)
checks jar and library hashes each round, runs checked JNI before timing
each pair of builds, and validates the ordered samples and sinks.

Each comparison has two series of 16 rounds. Four fresh JVMs per round
alternate ABBA and BAAB, with the opposite start in series two. Timed
JVMs run sequentially without checked JNI. The mode is `time`, `vector`
or `take`.

```sh
taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
  -Xbatch -Djava.library.path=target/release -jar bench.jar "$mode"
```

For each case use the JVM median ns per call, then average the two
adjacent log ratios of merge to control per round. Transform the series
median and ranks 4 and 13 back to percent changes. A loss needs both
intervals above zero and positive medians in both orders in each series.
A gain requires the reverse. Other results are unresolved and can include
small losses. Under independent rounds with a common continuous median,
coverage is 97.87% per series and at least 95% jointly for both series of
one case. Host activity can correlate rounds. There is no simultaneous
claim across cases. Batches 3–9 reuse the same launches.

## Host activity and limits

The Linux 7.0.0-56-generic x86-64 host had an Intel Core i7-7700K with
four physical cores and eight logical CPUs. On 2026-12-28 UTC the
[sampler](../../layout/isolation/load.sh) on CPU 2 recorded load,
compiler and JVM counts and CPU ticks about every two seconds.
[Host samples and summaries](tables.md#host-activity) cover CPU 4 and its
sibling CPU 0. Sampling can miss brief interference.

We repeated complete comparisons that overlapped compilation, keeping
all their data separate. A build started during the [first mixed
comparison](initial.csv). We decided to repeat it when the compiler
appeared, before seeing the results. After that build finished,
`mpstat -P ALL 1 15` showed 93.15% idle overall, 91.34% on CPU 4 and
94.14% on CPU 0. The mixed repeat completed before another build
overlapped the end of [vector](initial-vector.csv) and all of
[take](initial-take.csv) against preceding develop. Build activity
appeared in 81/102, 2/21 and 14/14 samples respectively in the initial
comparisons. Neither target loss cleared the rule in those comparisons.
We waited before repeating both isolated workloads and comparing them
with 0.5.1. None of the 160 samples from the five quiet comparisons
showed a compiler, Cargo or more than one JVM. All launches used the
same frozen files for each build.

The five quiet comparisons cover 640 fresh timed JVMs and 23,040 measured
batch totals. The three initial comparisons add 384 JVMs and 18,432
totals. None were trimmed. Workloads have separate rounds, different JVM
histories and different work between timers. Compare builds within each
workload. Different decisions alone cannot establish an interaction
between workload and build or identify a cause. The findings apply to
these builds on one host.

## Reproduce

From the repository root, replay the saved tables. The second command
prints each adjacent pair and round score in both windows. The last
command checks the previous evidence with the same summarizer.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/getters/isolation
bash "$here/tables.sh" | diff -u "$here/tables.md" -
bash "$here/tables.sh" --pairs
bash "$bench/getters/tables.sh" | diff -u "$bench/getters/tables.md" -
```

For fresh timings use an empty destination, the three source commits,
cached Cargo dependencies, an idle host with the same topology and the
tools on PATH. We used Rust and Cargo 1.93.0 (x86_64-unknown-linux-gnu,
LLVM 21.1.8), Kotlin/JVM 2.1.0, Temurin 17.0.21.1+2, Python 3.14.9,
Bash 5.3.9, Git 2.53.0, GNU nm 2.46 and taskset 2.41.3. Native hashes
and addresses can change on rebuild.

```bash
out=target/getters-isolation
bash "$bench/getters/prepare.sh" "$out" --isolation
bash "$here/measure.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
for window in '' --late; do
    python3 -B "$bench/summarize.py" $window "$out/direct/results.csv"
    for pair in direct release; do
        for mode in vector take; do
            python3 -B "$bench/summarize.py" $window "--$mode-only" "$out/$pair/$mode.csv"
        done
    done
done
```

The saved `mixed.csv` comes from `direct/results.csv`. The isolated files
use the comparison directory as a prefix, e.g. `release/take.csv` becomes
`release-take.csv`. Each workload has a matching `-load.csv`.
The `initial` files retain the first direct comparisons that overlapped
other builds. After saving those results and their load samples separately,
we used `bash "$here/measure.sh" "$out" --isolated` to run just the four
isolated comparisons.

To check that adding modes left the mixed method intact, we also
rebuilt the stock jars before timing. Their hashes matched the previous
measurement and `javap` showed the same mixed method on both APIs.

```bash
stock=target/getters-stock
mkdir -p "$stock"/{A,B}
for side in A B; do
    for sub in examples target; do
        ln -s "$(realpath "$out/$side/$sub")" "$stock/$side/$sub"
    done
done
bash "$bench/compile.sh" "$stock"
grep '[AB]/bench.jar' "$bench/getters/sha256.txt" | (cd "$stock" && sha256sum -c -)
for side in A B; do
    for dir in "$stock" "$out"; do
        javap -p -c -classpath "$dir/$side/bench.jar" BenchKt |
            sed -n '/^  private static final void timeCalls();/,/^$/p' > "$dir/$side/timeCalls.txt"
        test -s "$dir/$side/timeCalls.txt"
    done
    diff -u "$stock/$side/timeCalls.txt" "$out/$side/timeCalls.txt"
done
```

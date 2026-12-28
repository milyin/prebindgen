# Retained Kotlin item delivery after getter inlining

**The earlier slowdown for unlabelled callbacks did not repeat.** Kotlin
callers still use `storageCallback(s, item, onError)` to deliver a stored
row. In the first mixed series that call went from 161.39 to 161.72 ns
against the parent, compared with 159.54 to 162.20 ns
[previously](../tables.md). Neither label showed a conclusive change
against the parent in mixed calls or alone. Both workloads beat 0.5.1
with either label.

Paired changes below give series one / two. Positive means the getter
merge took longer. The [full tables](tables.md) show both launch orders,
intervals, same-build repeats and decisions for each window.

| Label | Batches | Mixed vs parent | Item only vs parent | Mixed vs 0.5.1 | Item only vs 0.5.1 |
| --- | --- | ---: | ---: | ---: | ---: |
| Null | 1–9 | +0.18% / −0.53% | +0.40% / +0.48% | −17.43% / −17.11% | −16.37% / −16.32% |
| Null | 3–9 | −0.29% / −0.57% | +0.51% / +0.48% | −17.45% / −17.09% | −16.28% / −16.17% |
| Text | 1–9 | +1.51% / +0.61% | −0.48% / +0.14% | −17.67% / −17.32% | −13.39% / −13.87% |
| Text | 3–9 | +1.60% / +0.43% | −0.67% / +0.31% | −17.53% / −17.38% | −12.94% / −13.96% |

**Mixed calls against the parent.** The [first study](../../tables.md)
left unlabelled delivery unresolved (+0.53% and +0.56%). The
[next study](../tables.md) found a loss (+2.20% and +2.44%), with 29
of 32 rounds slower. Here only 14 of 32 were slower, falling to 12 with
batches 3–9. The first series split by order and both intervals spanned
zero. With text, 20 of 32 rounds were slower and both orders leaned
slower in both series. Both intervals still crossed zero in each window.

**Item only against the parent.** With no label the merge was slower
in 23 of 32 rounds. Both launch orders leaned slower in both series.
The all-batch intervals spanned zero (−0.13% to +1.22% and −0.03% to
+1.25%). Dropping the first two batches put only the second interval
above zero. Median same-build variation was 0.45–0.96% across all nine
batches, comparable to the paired changes. A small loss remains possible.
With text the two series leaned in opposite directions and 16 of 32
rounds were slower. Neither label met the loss or gain rule in either
window.

**Against 0.5.1.** Both labels were faster in all 32 rounds of each
workload in both windows. The merge saved about 17% in mixed calls.
In isolation it saved about 16% without a label and 13–14% with text.
All ten other mixed cases also met the gain rule in both windows. These
release comparisons include changes that predate the getter merge,
including the [optional-string fix](https://github.com/milyin/prebindgen/issues/1118).
They cannot tell us what changed relative to the parent.

**Other mixed calls against the parent.** Two losses from the first study
that were unresolved in the next one reappeared here. Reading 16
unlabelled rows took 1.57% and 1.75% longer (26/32 slower rounds).
Replacing one text row took 3.18% and 2.55% longer (29/32). Both met the
loss rule in both windows, though the second vector interval started at
just +0.02% over all batches. Reading the first unlabelled row improved
by 2.04% and 2.53%. The other cases were unresolved. We did not repeat
vector or replacement in isolation.

## What ran

We followed the [fixed protocol](../../../README.md#protocol-fixed-before-timing).
[Preparation](../../prepare.sh) used three fresh Git archives with independent
release directories. These letters identify the [frozen files](sha256.txt)
and [JNI entries](entries.txt). In the [tables](tables.md) and CSVs, A always
means the indicated control and B always means the getter merge.

| Build | Source | Role |
| --- | --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | Release control |
| B | [Preceding develop](https://github.com/milyin/prebindgen/tree/143900b0892b094a8ea0fa462e06de15a88e7827) | First parent of the merge |
| D | [Getter merge](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f) | Candidate in every comparison |

All three builds used
`CARGO_INCREMENTAL=0 cargo build --locked --offline --release -p perftest-kotlin`
with default profiles and the [same locks](../README.md#builds-and-checks).
Generated Rust and Kotlin matched the source snapshots. Both develop
builds had identical generated trees and byte-identical benchmark jars.
[Record layouts](../../layout.csv) matched the previous study.

The [mixed caller](../../../Bench.kt) still runs take, get, item delivery,
slice put, vector get and batch delivery in that order. Its sink is
52,288,000. [Item only](Item.kt) creates one store and one retained
handler per JVM. For each label, it seeds one row with ID 42, times
16,000 calls to `storageCallback(s, item, onError)` and checks the change
in the sink. Only delivery and adding the ID run inside the timer. The
final sink is 25,536,000. Both workloads alternate which label goes first,
starting with null and then `"hello, payload"`. Ten warmup passes precede
nine measured passes. Setup, checks and close stay outside timing.

[Separate checks](check.sh) rebuilt the original jars for both APIs.
Their hashes matched the [original study](../../sha256.txt). The
`javap -p -c` output for the mixed method and its two callback bodies
matched with the extra mode after ignoring the constant pool index of
the string `"it"` in the two callback bodies. Both develop libraries export
a 0x196-byte item delivery entry and a 0x27c-byte handler constructor.
Their addresses changed. Equal sizes do not prove equal instructions. The
[delivery loop](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-flat/src/labelled_storage.rs#L118-L123)
calls neither getter.

With `-Xcheck:jni`, the common caller checked empty storage, both single
rows, ordered mixed rows including null, empty and accented text, clear,
reuse and closure. [Recovery](../../../layout/Recovery.kt) checked delivery
of all four rows even when the first two callbacks threw, a second full
delivery with the same handler, readback and closure. All builds passed
these checks and [snapshot checks](../../Snapshots.kt). The merge also
passed the [shipped smoke tests](../../../integrated/check.sh). Closed
flags show visible release. We did not measure native allocations.

## Timing and analysis

[The runner](measure.sh) checks all hashes before and after each
comparison. [measure.py](../../../measure.py) checks the jars and libraries
every round, runs checked JNI before timing each pair of builds and checks
the order, counts and sink of each timed launch. Timed JVMs run one at a
time on CPU 4 without checked JNI. The mode is `time` or `item`.

```sh
taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
  -Xbatch -Djava.library.path=target/release -jar bench.jar "$mode"
```

Each comparison has two series of 16 rounds, alternating ABBA and BAAB
with the opposite start in series two. Each letter is a fresh JVM.
For each case use the median ns per call in each JVM, then average the two
adjacent log ratios of merge to control per round. Transform the median
round score and sorted ranks 4 and 13 back to percentage changes. A loss
needs both intervals above zero and both launch orders' medians positive
in each series. A gain requires the reverse. All other results are
unresolved. Under independent rounds with a common continuous median,
coverage is 97.87% per series and at least 95% jointly for both series of
one case. Host activity can correlate rounds. There is no simultaneous
claim across cases. Batches 3–9 reuse the same launches.

## Host activity and limits

The host ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K
(four physical cores, eight logical CPUs). On 2026-12-28 UTC the
[sampler](../../../layout/isolation/load.sh) on CPU 2 recorded load,
compiler and JVM counts, and CPU ticks about every two seconds.
[Host samples and summaries](tables.md#host-activity) cover CPU 4 and its
sibling CPU 0. Sampling can miss short interference.

A Rust build began during the first mixed comparison against the parent.
We decided to repeat the whole comparison on seeing compilation,
before examining its results. The [contended run](initial-direct-mixed.csv)
had 127 of 133 samples with competing builds. The sibling was only
38% idle. Both labels were unresolved in both windows, with the second
unlabelled interval reaching +18.69% over all batches. We kept both
series separate. After compilation stopped, `mpstat -P ALL 1 15`
showed 90.76% idle overall, 89.27% on CPU 4 and 93.59% on CPU 0.

We then ran item only against the parent and both workloads against
0.5.1. The [second mixed attempt](second-direct-mixed.csv) against the
parent overlapped builds near the end (12 of 92 samples). Both item
cases were again unresolved. We retained that full run separately and
repeated after another idle check (89.83% overall, 93.34% on CPU 4 and
87.97% on CPU 0). All attempts used the same frozen files.

None of the 229 samples for the four quiet comparisons showed a compiler,
Cargo or a second JVM. Those comparisons cover 512 fresh timed JVMs and
32,256 measured batch totals. The two contended attempts add 256 JVMs
and 27,648 totals. No rounds or outliers were removed. Same-build repeats
can be noisy even without observed competition. For example, one mixed
text replacement repeat differed by 131%.

Compare builds within a workload. The workloads have different JVM
histories and separate rounds. The measurements cannot establish a
workload interaction, equivalence or a cause. They cover one host and
one set of binaries per build.

## Reproduce

From the repository root, regenerate every table and print the underlying
pairs and round scores for both windows. The loop checks that the previous
tables still replay with the same summarizer and load report.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/getters/isolation/item
bash "$here/tables.sh" | diff -u "$here/tables.md" -
bash "$here/tables.sh" --pairs
for study in getters/isolation getters layout/isolation; do
    bash "$bench/$study/tables.sh" | diff -u "$bench/$study/tables.md" -
done
```

For fresh timings use an empty destination, the three Git commits, cached
Cargo dependencies and a quiet host with the same CPU topology. We used
Rust and Cargo 1.93.0 (x86_64-unknown-linux-gnu, LLVM 21.1.8), Kotlin/JVM
2.1.0, Temurin 17.0.21.1+2, Python 3.14.9, Bash 5.3.9, Git 2.53.0, GNU nm
2.46 and taskset 2.41.3. Native hashes and addresses can change on rebuild.

```bash
out=target/getters-item
bash "$bench/getters/prepare.sh" "$out" --item
bash "$here/check.sh" "$out"
mpstat -P ALL 1 15
bash "$here/measure.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
for pair in direct release; do
    for window in '' --late; do
        python3 -B "$bench/summarize.py" $window "$out/$pair/results.csv"
        python3 -B "$bench/summarize.py" $window --item-only "$out/$pair/item.csv"
    done
done
```

Each comparison directory supplies `results.csv` for mixed calls and
`item.csv` for item only. We prefix each saved file with its comparison
directory, e.g. `direct/results.csv` becomes `direct-mixed.csv` and
`release/item.csv` becomes `release-item.csv`. The corresponding
`mixed-load.csv` and `item-load.csv` use the same prefixes.

To repeat a comparison, first move both outputs aside. We saved
`direct/results.csv` and `direct/mixed-load.csv` under the prefixes
`initial-` and `second-` for the two attempts that overlapped builds.
Each time we repeated the entire comparison with
`bash "$here/measure.sh" "$out" direct-mixed`.

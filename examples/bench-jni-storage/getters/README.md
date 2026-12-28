# Kotlin storage reads after the owned C batch merge

Kotlin callers still read the first row with `storageGet(s, onError)`
and the ordered list with `storageGetVec(s, onError)`. Both calls took
less time than in 0.5.1 with either label setting. In the first series,
an unlabelled single read fell from 170.95 to 154.18 ns. A list of 16
rows with `"hello, payload"` on each fell from 6.82 to 2.42 µs.

The [full tables](tables.md) give times, paired intervals, launch orders
and same-build variation. Each result shows the paired percentage
changes for series one and two using all nine batches. Negative means
faster on the merged build. All four comparisons with 0.5.1 met the
gain criterion in both windows.

| Read | Against 0.5.1 | Against preceding develop |
| --- | ---: | ---: |
| First, null | −9.91 / −9.85 | −1.16 / −1.20 · gain |
| First, text | −17.42 / −18.26 | −0.36 / −1.25 · unresolved |
| 16 rows, null | −81.03 / −80.88 | +2.16 / +2.33 · loss |
| 16 rows, text | −64.85 / −64.77 | +0.65 / +0.43 · unresolved |

**Two losses against the preceding build need separate investigation.**
The unlabelled vector rose from 545.71 to 559.48 ns in series one and
544.93 to 559.27 ns in series two. The paired intervals were +1.46% to
+2.98% and +1.26% to +3.33%. Replacing one row via `storagePutByTake` with text took about 5 ns longer
(+3.39% and +3.29%). Both orders were slower in each series for each
case. Batches 3–9 still show both losses (+1.94% and +2.48% for the
vector, +3.43% and +3.30% for take). A fresh comparison with each
operation isolated could check whether they depend on the mixed caller.
The measurements cannot identify a cause for either change.

The unlabelled first row improved in both windows. The first interval
for a single text row reached +0.03%, leaving the primary result
unresolved. Batches 3–9 alone show a gain (−0.43% and −1.80%). The
text vector leaned slower in both orders but the first interval crossed
zero in both windows. The other seven controls were unresolved against
the preceding build throughout.

All eight surrounding cases also beat 0.5.1 in both analysis windows.
This is the mixed workload. See the [earlier isolated writes](../slice/isolated/README.md)
for how the surrounding calls can change the results.

## What ran

[Preparation](prepare.sh) used three clean Git archives and independent
release directories. The build letters in [SHA-256](sha256.txt),
[layout](layout.csv) and [native symbols](symbols.txt) identify these pins.

| Build | Source | Role in the timing CSVs |
| --- | --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | A in [release](release.csv) |
| B | [Preceding develop](https://github.com/milyin/prebindgen/tree/143900b0892b094a8ea0fa462e06de15a88e7827) | A in [direct](direct.csv) |
| D | [Owned batch merge](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f) | B in both comparisons |

All three used `CARGO_INCREMENTAL=0 cargo build --locked --offline --release -p perftest-kotlin`
with default profiles. A used the [release lock](../A.lock.snapshot).
Both develop builds used the [develop lock](../B.lock.snapshot) with
one additional local dependency of `example-cbindgen` on
`prebindgen-declarations`. No versions changed. Each lock matched its
input after compilation. The release generator rewrites source files,
which matched the original archive. Both develop output trees matched
their snapshots and each other. The develop benchmark jars were identical.

All three Rust fixtures clone the first row or the nonempty vector.
[0.5.1 JNI](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/src/generated_bindings.rs#L5104-L5430)
clones labels again for a builder or per-row fold. On develop the
[JNI methods](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-kotlin/generated/bindings.rs#L807-L1030)
move the single label into conversion and encode the batch for
[Kotlin](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-kotlin/generated/kotlin/io/prebindgen/perftest/labelled/Functions.kt#L71-L115)
to decode from a byte array. Only the two
[inline hints](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-flat/src/labelled_storage.rs#L55-L88)
changed in the shared fixture and JNI projects between B and D.
The standalone labelled getter symbols disappeared. The exported JNI
methods grew from 0x382 to 0x3c0 and 0xcd9 to 0xd06 bytes respectively.
The direct comparison includes any changes to native code placement.

### Correctness before timing

Separate `-Xcheck:jni` launches used the release libraries. The
[stock checks](../Bench.kt) cover absent values, repeated reads, ordered
mixed labels, input reuse, callbacks and handle closure. The separate
[snapshot test](Snapshots.kt) holds the first row and two distinct lists
of 16 rows across replacement by an unlabelled row, clear, reverse-order
refill and storage closure. It compares all fields against saved copies.
[Recovery](../layout/Recovery.kt) throws on the first two callbacks, then
checks complete delivery and a fresh vector read. The merged build also
ran the [shipped storage checks](../integrated/check.sh), including
malformed input and handler reuse. Expected callback errors appeared
without JNI warnings. Closed flags establish visible release only.
These checks do not count native allocations.

### Timing and interpretation

[The runner](measure.sh) used the unchanged [mixed caller](../Bench.kt)
and [fixed protocol](../README.md#protocol-fixed-before-timing) for each
control separately. Each comparison ran two 16-round series of four fresh
JVMs per round, alternating ABBA and BAAB and reversing the starting
order in series two. The same merged files served both comparisons.
[measure.py](../measure.py) checks artifact hashes at each round and
afterward. The checked preflight must print only `OK` for each side.
The 256 timed JVMs ran sequentially without checked JNI.

```sh
taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
  -Xbatch -Djava.library.path=target/release -jar bench.jar time
```

Ten warmup passes precede nine measured passes with alternating label
order. Each pass times 16,000 calls each to take, get and retained item
delivery, then 1,000 calls each to slice put, vector get and retained
batch delivery for each label. Reads consume the id or list size. Each
launch checks a sink of 52,288,000. The CSVs retain all 27,648 elapsed
batch totals, including outliers.

The primary estimate uses each JVM's median ns per call over batches
1–9. The round score averages the two adjacent log ratios of merged to
control. The tables convert the series median and ranks 4 and 13 back
to percentage changes. A loss requires both intervals above zero and both launch-order
medians positive in both series. Reverse the signs for a gain. Otherwise
the direction remains unresolved, which permits small losses. Under
independent rounds with a common continuous median, coverage is 97.87%
per series and at least 95% jointly for the two series of one case.
Shared host activity can correlate rounds. There is no simultaneous
guarantee across cases. Batches 3–9 reuse the same launches to check
sensitivity to early batches.

## Host activity

The Linux 7.0.0-56-generic x86-64 host had an Intel Core i7-7700K with
four physical cores and eight logical CPUs. Builds finished before
timing on 2026-12-28 UTC. The [sampler](../layout/isolation/load.sh) on
CPU 2 recorded process counts, load and CPU ticks about every two seconds.
Idle percentages use the change in idle ticks divided by the change in
total ticks between the first and last samples.

| Control | Samples | One-minute load min / median / max | CPU 4 idle | Sibling CPU 0 idle |
| --- | ---: | ---: | ---: | ---: |
| [0.5.1](release-load.csv) | 95 | 2.51 / 2.83 / 3.89 | 0.57% | 93.56% |
| [Preceding develop](direct-load.csv) | 91 | 2.33 / 2.51 / 2.80 | 0.63% | 93.90% |

No sample showed a compiler, Cargo or more than one JVM. Short jobs can
escape sampling. The sibling had bursts of activity and individual JVMs
varied widely. For example, median absolute repeats for the unlabelled
vector against preceding develop were 0.77–0.86%, with one repeat as
high as 86.83%. Results apply to these builds and this workload on one
shared host.

## Reproduce

From the repository root, replay both windows for every operation.
The summarizer checks schedule, counts, sinks and medians before printing
the tables. Use `--pairs` for the individual changes and round scores.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/getters
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for file in "$here/release.csv" "$here/direct.csv"; do
    python3 -B "$bench/summarize.py" --pairs "$file"
    python3 -B "$bench/summarize.py" --late --pairs "$file"
done
```

For fresh measurements use all three commits, cached Cargo dependencies,
a new destination and an idle host with the same CPU topology. We used
Rust and Cargo 1.93.0 (x86_64-unknown-linux-gnu, LLVM 21.1.8), Kotlin/JVM
2.1.0, Temurin 17.0.21.1+2, Python 3.14.9, Bash 5.3.9, Git 2.53.0,
GNU nm 2.46 and taskset 2.41.3. Put the compilers and Java on PATH.
Native hashes and addresses may differ on rebuild.

```bash
out=target/getters
bash "$here/prepare.sh" "$out"
diff -u "$here/layout.csv" "$out/layout.csv"
bash "$here/measure.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
for pair in release direct; do
    python3 -B "$bench/summarize.py" "$out/$pair/results.csv"
    python3 -B "$bench/summarize.py" --late "$out/$pair/results.csv"
done
```

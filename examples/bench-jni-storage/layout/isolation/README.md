# Do the three JNI storage slowdowns persist in isolation?

**None met the loss rule in isolation.** Only text vector reads met it
in the new mixed run. Text slice puts and unlabelled batch callbacks
remain unresolved in both new workloads. Dropping the first two measured
batches preserved these decisions.

The [saved confirmation](../confirmation/README.md) found all three
losses on earlier builds of the same two commits. For
[issue 1150](https://github.com/milyin/prebindgen/issues/1150), we
compared the mixed caller with three isolated callers on one fresh
pair of releases. Entries are paired changes in time per 16-row call
for series 1 / 2. Positive means slower with the shared layout.

| Operation | Batches | Saved mixed | New mixed | Isolated |
| --- | --- | ---: | ---: | ---: |
| Text slice put | 1–9 | +1.10% / +1.40% | +0.38% / +0.37% | −0.21% / −0.15% |
| | 3–9 | +1.52% / +1.62% | +0.56% / −0.09% | −0.41% / −0.30% |
| Text vector read | 1–9 | +1.78% / +1.66% | +2.94% / +1.71% | +1.03% / +0.23% |
| | 3–9 | +1.93% / +1.89% | +2.87% / +1.91% | +0.66% / +0.34% |
| Unlabelled batch callback | 1–9 | +5.07% / +2.53% | +0.95% / −0.86% | +0.18% / −0.16% |
| | 3–9 | +4.73% / +2.89% | +0.93% / −1.17% | +0.70% / −0.13% |

* **Text vector read showed a loss only in mixed runs.** All 32 fresh
  mixed rounds were slower in both windows. In isolation, 23 of 32
  rounds were slower over batches 1–9, but both intervals crossed zero.
  Over batches 3–9 the first interval was +0.27% to +2.00%. The second
  still spanned zero and the BA median was −0.05%.
* **Text slice put and unlabelled callback** had intervals spanning
  zero in both new workloads, series and windows. Isolated puts split
  by launch order over batches 1–9. Callback estimates changed sign
  between series in both workloads. Median same-build variation for
  mixed unlabelled callbacks reached 4.50% over batches 1–9.
* **Controls.** The isolated unlabelled vector gain depended on early
  batches. The first series' upper bound rose to +0.03% over batches
  3–9. Unlabelled puts remained unresolved even with a slightly positive
  first lower bound in late isolation (+0.003838%, rounded to +0.00%).
  One same-build repeat differed by 41.35% for this case. The
  [full tables](tables.md) retain all controls and outliers.

The isolated runs change the work between timers and the JVM's history.
For example, A's first-series median text read took 4.57 µs in isolation
and 2.34 µs in mixed. Compare B with A within each workload. The rounds
across workloads are unpaired. The new jars include additional entry
points and the native hashes differ from the saved confirmation.
These results cannot establish equivalence, measure an interaction
between workloads or attribute a change to stride, copying, code
placement or JVM compilation.

## Builds and checks

We rebuilt the [confirmation pair](../confirmation/README.md#builds-and-correctness)
from fresh archives. The [layout probe](../layout.rs) gave the same
[results](layout.csv) for both copies of each release crate. The build
directories in the [hash list](sha256.txt) use the layout runner's names.

| CSV | Directory | Develop revision | Stride | Alignment | Offsets in bytes for id, seq, value, flag, label |
| --- | --- | --- | ---: | ---: | --- |
| A | B | [ce7083398beb91c7e33dbef0dad175551206bb24](https://github.com/milyin/prebindgen/tree/ce7083398beb91c7e33dbef0dad175551206bb24) | 32 | 8 | 0, 24, 8, 28, 16 |
| B | D | [7e4f562ffddeed5187ff8264a66b03ace9e9d938](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938) | 40 | 8 | 0, 8, 16, 24, 32 |

The flat fixture gained `#[repr(C)]` and a comment edit. Generated Rust
and 25 Kotlin files matched across both builds and their committed
snapshots. Both benchmark jars were byte-identical. They include all
four modes. Each native library stayed fixed across workloads. The
[runner](time.sh) checked all seven hashes before and after each
comparison, and [measure.py](../../measure.py) checked the four timed
artifacts at every round and at the end.

Both builds passed [checked JNI](../check.sh) before timing.
[Bench.kt](../../Bench.kt) checked null, empty, accented and plain text
labels, order, replacement, input reuse, repeated reads and delivery,
clear and closure. [Batch.kt](../../isolation/Batch.kt) checked repeated
delivery from two seeded stores through one handler.
[Recovery.kt](../Recovery.kt) checked both expected exceptions, two
ordered passes with the same handler, readback and closure. D also
passed the [shipped storage checks](../../integrated/check.sh) including
reentrant recovery. No checked JNI warnings appeared.

## Workloads

We ran these comparisons sequentially. Every 16-row call used indices
0–15 and either null on every row or `"hello, payload"` on every row.
Each pass timed 1,000 calls per label and operation. The
[storage implementation](../../../perftest-flat/src/labelled_storage.rs)
still clones the borrowed slice with `to_vec()` on replacement and
clones the stored vector on read. Delivery borrows the slice.

* [Mixed](mixed.csv) uses the unchanged `timeCalls` loop on one store.
  For each label, take, get and retained item delivery (16,000 calls
  each) precede slice, vector and batch. The final sink is 52,288,000.
* [Slice](slice.csv) runs [only replacements](Isolated.kt) inside the
  timer. As in mixed, it seeds the store before each label, reuses
  the input and checks the entire vector after the timer. Puts return
  no value, so the CSV sink is zero.
* [Vector](vector.csv) runs [only reads](Isolated.kt), accumulating
  returned list sizes. Like the callback run it seeds one store per
  label before warmup and alternates between them.
* [Batch](batch.csv) reuses the [callback loop](../../isolation/Batch.kt)
  verbatim with one retained handler. Both vector and batch check
  a final sum of 608,000 including warmups.

## Protocol

Each comparison followed the [fixed protocol](../../README.md#protocol-fixed-before-timing).
Each fresh JVM ran ten warmup passes then nine measured passes, alternating
which label ran first, starting with null. Setup and cleanup stayed
outside timing. Checked JNI ran in separate processes. Timed JVMs used
CPU 4 with checked JNI off and
`-Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 -Xbatch`.
Each of two 16-round series alternated ABBA and BAAB, starting with
ABBA in the first and BAAB in the second. We retained all 20,736 new
batch totals across 512 timed JVMs.

The [tables](tables.md) apply the [per-case rule](../../integrated/README.md#interpretation)
separately to each workload and window, including the saved confirmation.
We used each JVM's median ns per call from batches 1–9 and repeated
the analysis on batches 3–9. Each round averages two adjacent log(B/A)
ratios. We convert the median and ranks 4 and 13 of the 16 scores to
percent. A loss requires both intervals above zero and positive medians
for both launch orders in each series. A gain reverses the signs.
Other results are unresolved. Intervals assume independent rounds with
a common continuous median and give no simultaneous guarantee across cases.

## Host load

The host ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K
with eight logical CPUs. On 2026-12-26 the [sampler](load.sh) on CPU 2
recorded [154 samples](load.csv) about two seconds apart. Each showed
at most one JVM and no compiler or Cargo process. One-minute load
fell from 4.49 to 1.94 with a median of 1.89. Between the first and
last samples CPU 4 was 1.44% idle and its sibling CPU 0 was 97.33%
idle, using the [repeat's counters](../repeat/README.md#host-load).
Sampling can miss short jobs. Pinning cannot exclude host contention.

## Reproduce

From the repository root, replay both windows and print every adjacent
pair and round score with Bash 5.3.9 and Python 3.14.9.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/layout/isolation
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for mode in mixed slice vector batch; do
    flags=()
    if [[ $mode != mixed ]]; then flags=("--$mode-only"); fi
    python3 -B "$bench/summarize.py" "${flags[@]}" --pairs "$here/$mode.csv"
    python3 -B "$bench/summarize.py" "${flags[@]}" --late --pairs "$here/$mode.csv"
done
```

For a new run, start with both commits available in Git, a fresh output
directory, cached dependencies and CPU 4 free. We used Rust and Cargo
1.93.0 (`x86_64-unknown-linux-gnu`, LLVM 21.1.8), Kotlin/JVM 2.1.0,
Temurin 17.0.21.1+2, Git 2.53.0, GNU tar 1.35, GNU sed 4.9 and
taskset 2.41.3. The [build script](../run.sh) uses `git archive`,
the [saved lock](../../B.lock.snapshot), `CARGO_INCREMENTAL=0` and
`cargo build --locked --offline --release -p perftest-kotlin` for both
sides. Native hashes can vary with build paths. Finish compilation
before starting the sampler and keep other builds off the host.

```bash
out=target/isolate
bash "$bench/layout/run.sh" "$out" --prepare-isolation
diff -u "$here/layout.csv" "$out/layout.csv"
cmp "$out/B/bench.jar" "$out/D/bench.jar"
(
    taskset -c 2 bash "$here/load.sh" > "$out/load.csv" &
    monitor=$!
    trap 'kill "$monitor"' EXIT
    bash "$here/time.sh" "$out"
)
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$bench/summarize.py" "$out/direct/results.csv"
for op in slice vector batch; do
    python3 -B "$bench/summarize.py" "--$op-only" "$out/direct/$op.csv"
done
```

The mixed results are saved here as `mixed.csv`. Add `--late` to
each summary for batches 3–9.

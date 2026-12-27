# Do the three JNI storage slowdowns repeat?

**Yes.** On fresh builds, text slice puts, text vector reads and
unlabelled batch callbacks all took longer with the shared layout.
Both launch orders agreed in both series. **All three losses persisted
after dropping the first two measured batches.**

These are paired changes in time per 16-row call on the fresh builds.
Pairs show series 1 / 2. Slower rounds count positive paired changes
out of 16 per series, using batches 1–9.

| Operation | Batches 1–9 | Slower rounds | Batches 3–9 | Result in both windows |
| --- | ---: | ---: | ---: | --- |
| Text slice put | +1.10% / +1.40% | 14 / 15 | +1.52% / +1.62% | loss |
| Text vector read | +1.78% / +1.66% | 16 / 15 | +1.93% / +1.89% | loss |
| Unlabelled batch callback | +5.07% / +2.53% | 15 / 14 | +4.73% / +2.89% | loss |
| Unlabelled slice put (control) | −1.06% / −0.93% | 1 / 0 | −0.90% / −0.93% | gain |

[Full tables for all three comparisons](tables.md) show each interval,
launch order and same-build variation. Each run stands on its own.

* The [first run](../direct.csv) left all three selected cases unresolved
  in both windows. The [repeat](../repeat/direct.csv) found losses in
  both windows for all three. For batches 1–9 the estimates were +1.05% /
  +1.10% for text puts, +1.83% / +1.65% for text reads and +2.83% /
  +5.90% for callbacks. The fresh builds confirm the direction. The size
  of the callback loss is less certain. In the fresh run, median absolute
  variation between launches of the same build reached 4.44% for callbacks,
  compared with 1.05% for text puts and 1.44% for text reads.
* **Only the first run's control loss depended on the early batches.**
  Its first lower bound was [just +0.002721%](../tables.md#null-slice-lower-bounds-against-develop-before-reprc).
  With batches 3–9 both intervals crossed zero. The repeat pointed down
  but remained unresolved in both windows. Here the control met the gain
  rule in both. The three runs give no consistent direction for this put.

These end-to-end timings cover one host and one mixed workload. They
cannot separate record stride, copying, JNI conversion, native code
placement or JVM effects. The other eight cases provide workload context.
The [earlier comparison with 0.5.1](../README.md) used a different
control and was outside this run.

## Builds and correctness

[Issue 1148](https://github.com/milyin/prebindgen/issues/1148) selected
three cases from the [repeat](../repeat/README.md) and kept unlabelled
puts as a control. We ran the [direct procedure](../run.sh) once using
fresh archives of the same two develop revisions. The CSV build IDs differ
from the directory names in [the hash list](sha256.txt).

| CSV | Directory | Revision | Stride | Alignment | Offsets in bytes for id, seq, value, flag, label |
| --- | --- | --- | ---: | ---: | --- |
| A | B | [ce7083398beb91c7e33dbef0dad175551206bb24](https://github.com/milyin/prebindgen/tree/ce7083398beb91c7e33dbef0dad175551206bb24) | 32 | 8 | 0, 24, 8, 28, 16 |
| B | D | [7e4f562ffddeed5187ff8264a66b03ace9e9d938](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938) | 40 | 8 | 0, 8, 16, 24, 32 |

The [probe](../layout.rs) reproduced the [offsets and strides](layout.csv)
in both copies of each release crate. The flat fixture adds `#[repr(C)]`
and updates a comment. Generated Rust and all 25 Kotlin files matched
each other across builds and matched their committed snapshots.

Before timing, both builds passed [checked JNI](../check.sh).
[Bench.kt](../../Bench.kt) verified empty storage, mixed absent, empty,
Unicode and plain text labels, replacement, input reuse, order, repeated
reads and delivery, clearing and closure. [Recovery.kt](../Recovery.kt)
raised both expected exceptions, checked two complete ordered passes
using the same handler, read the rows back and verified that both owners
closed. D also passed the [shipped storage tests](../../integrated/check.sh),
including reentrant recovery. No checked JNI warnings appeared.

## Timing and interpretation

The [unchanged runner](../../measure.py) launched 128 fresh JVMs on CPU 4
with checked JNI off and
`-Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 -Xbatch`.
Each ran ten warmup passes and nine measured passes. Each pass alternated
which label ran first, starting with absent before `"hello, payload"`.
Each label ran take, get and retained item callbacks (16,000 calls each),
then slice put, vector read and retained batch callbacks (1,000 calls of
16 rows each). Setup, seeding, put checks and cleanup stayed outside the
timers. The [13,824 raw totals](direct.csv) retain all 12 cases and every
outlier. Only the three selected cases and control enter the tables.

Each series alternated ABBA and BAAB for 16 rounds, starting with ABBA
in series one and BAAB in series two. For each JVM we took median ns per
call over batches 1–9, then separately over 3–9 to check sensitivity to
early batches. Each round averaged the two adjacent log ratios of B to A.
The [tables](tables.md) transform each series median and ranks 4 and 13
to percent. The [per-case rule](../../integrated/README.md#interpretation)
requires both intervals above zero and positive medians for both launch
orders in both series for a loss. A gain reverses the signs. All other
results remain unresolved. We applied the rule separately to each run
and window. The intervals assume independent rounds with a common
continuous median. There is no simultaneous guarantee across cases.

## Host load

The host ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K
with eight logical CPUs. Both release builds finished before timing.
[85 samples](load.csv) taken about two seconds apart on CPU 2 during
timing on 2026-12-26 showed at most one JVM and no compiler or Cargo
process. One-minute load fell from 5.18 to 1.69 with a median of 2.35.
CPU 4 was 0.56% idle and its sibling CPU 0 was 99.28% idle between
the first and last samples. We used the [same process counts and
CPU counters](../repeat/README.md#host-load) as the repeat. Sampling can
miss short jobs and pinning cannot exclude contention on a shared host.

## Reproduce

From the repository root with Bash 5.3.9 and Python 3.14.9, replay the
tables and inspect the paired changes for all three datasets.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/layout/confirmation
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for file in "$here/direct.csv" "$bench/layout/repeat/direct.csv" "$bench/layout/direct.csv"; do
    python3 -B "$bench/summarize.py" --pairs "$file"
    python3 -B "$bench/summarize.py" --late --pairs "$file"
done
```

For a new measurement, use a fresh destination, both revisions in Git,
cached dependencies and an idle CPU 4. We used Rust and Cargo 1.93.0
(`x86_64-unknown-linux-gnu`, LLVM 21.1.8), Kotlin/JVM 2.1.0, Temurin
17.0.21.1+2, Git 2.53.0, GNU tar 1.35, GNU sed 4.9 and taskset 2.41.3.
The [runner](../run.sh) uses `git archive`, the [same lock](../../B.lock.snapshot),
`CARGO_INCREMENTAL=0` and
`cargo build --locked --offline --release -p perftest-kotlin` for both
releases. It checks generated files, layouts and JNI behavior before
timing and verifies the timed artifacts at every round.

```bash
out=target/confirm
bash "$bench/layout/run.sh" "$out" --direct-only
diff -u "$here/layout.csv" "$out/layout.csv"
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$bench/summarize.py" "$out/direct/results.csv"
python3 -B "$bench/summarize.py" --late "$out/direct/results.csv"
```

The [seven hashes](sha256.txt) identify this run's artifacts relative to
the output directory. All five jars matched the [repeat](../repeat/sha256.txt).
Both native hashes differed. Native binaries can include build paths.

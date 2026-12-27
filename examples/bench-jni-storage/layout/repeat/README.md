# Does replacing 16 unlabelled rows still take longer?

**The earlier slowdown did not repeat.** With the shared layout,
unlabelled slice puts took about 1% less time in both series. Both
launch orders pointed down. One interval crossed zero in each analysis,
so the primary case remains **unresolved**.

| Case | Batches | Series 1 change % [interval] | Series 2 change % [interval] | Slower rounds | Result |
| --- | --- | ---: | ---: | --- | --- |
| Unlabelled | 1–9 | −1.09 [−1.41, −0.28] | −0.92 [−1.40, +1.38] | 3/16, 4/16 | unresolved |
| Unlabelled | 3–9 | −0.96 [−1.21, +0.73] | −0.79 [−1.59, −0.14] | 4/16, 3/16 | unresolved |
| Text | 1–9 | +1.05 [+0.79, +1.53] | +1.10 [+0.34, +1.72] | 16/16, 14/16 | loss |
| Text | 3–9 | +1.23 [+0.59, +1.78] | +1.19 [+0.27, +1.93] | 15/16, 15/16 | loss |

The [earlier comparison](../README.md#comparison-with-develop-before-the-layout-change)
found +2.84% and +2.79% for unlabelled puts. Both series had 13 slower
rounds. The first lower bound was only +0.002721%, and excluding the
first two batches brought both intervals across zero. This repeat
reversed the direction in both windows. Neither a persistent loss nor
a gain is established.

**The text control warrants follow-up.** It met the loss rule here,
including batches 3–9. Both orders agreed. The earlier text result
was unresolved. A separate repeat could test whether this small loss
persists across builds. These end-to-end times cannot distinguish the
effects of stride, cloning, label conversion or JVM behavior.

[Replayable tables](tables.md) show both runs, launch orders, same-build
variation and [unrounded bounds](tables.md#interval-endpoints-before-display-rounding).
With batches 1–9, median absolute changes between repeats of the same
build ranged from 0.42% to 0.59% for unlabelled puts and 0.49% to 0.72%
for text. One text repeat changed by 16.68%.

## What ran

[Issue 1146](https://github.com/milyin/prebindgen/issues/1146) specifies
**slice-null** as the primary case and **slice-text** as the control.
This is a fresh direct comparison. The [first run](../README.md) and
its [raw totals](../direct.csv) stay separate. We did not pool the runs
or repeat the comparison with 0.5.1.

| CSV | Build directory | Clean develop archive | Size | Alignment | Offsets for id, seq, value, flag, label |
| --- | --- | --- | ---: | ---: | --- |
| A | B | [ce7083398beb91c7e33dbef0dad175551206bb24](https://github.com/milyin/prebindgen/tree/ce7083398beb91c7e33dbef0dad175551206bb24) | 32 | 8 | 0, 24, 8, 28, 16 |
| B | D | [7e4f562ffddeed5187ff8264a66b03ace9e9d938](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938) | 40 | 8 | 0, 8, 16, 24, 32 |

The [probe](../layout.rs) reproduced the [byte offsets](layout.csv)
on both copies of each release crate. The diff in the Kotlin and flat
fixtures and JNI crates adds `#[repr(C)]` and edits a comment. Each
release generated one Rust file and 25 Kotlin files. They matched the
committed snapshots and each other byte for byte. The shipped callbacks
were unchanged.

Before timing, both builds passed [checked JNI](../check.sh).
[Bench.kt](../../Bench.kt) verified mixed absent, empty, Unicode and
plain text labels, row order, replacement, input reuse, repeated reads
and callback delivery, clearing and owner closure. [Recovery.kt](../Recovery.kt)
logged both intentional failures, completed two ordered deliveries with
the same handler, checked stored rows and closed both owners. D also
passed the [shipped storage checks](../../integrated/check.sh), including
reentrant recovery. No checked JNI warnings appeared.

## Measurement

The [runner](../../measure.py) launched 128 fresh JVMs on CPU 4 with
`-Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 -Xbatch`
and checked JNI off. Each JVM kept the ten warmup and nine measured
passes of the [mixed workload](../../README.md#protocol-fixed-before-timing).
Passes alternated label order between absent and `"hello, payload"`.
Each label ran take, get and retained item delivery (16,000 calls each),
then slice put, vector read and retained batch delivery (1,000 calls of
16 rows each). Seeding, verification and cleanup stayed outside timing.
[All 13,824 batch totals](direct.csv) include both repeats and all outliers.

The [decision rule](../../integrated/README.md#interpretation) uses
two series of 16 rounds, alternating ABBA and BAAB with opposite starts.
For each JVM, take median ns per call over the specified batches.
For each round, average the two adjacent log ratios of B to A.
Transform the median and ranks 4 and 13 of those 16 scores to percent.
A loss requires intervals wholly above zero and positive medians for
both launch orders in both series. A gain reverses the signs. Other
outcomes are unresolved. The intervals assume independent rounds with
a common continuous median and apply per case. Batches 3–9 test
sensitivity to early batches.

## Host load

The host ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K
with eight logical CPUs. Compilation finished before timing.
[86 samples](load.csv) taken every two seconds on CPU 2 during the run
on 2026-12-26 showed at most one JVM and no compiler or Cargo process.
One-minute system load fell from 4.77 after the builds to 1.99, with
a median of 2.25. CPU 4 was 0.58% idle and its sibling CPU 0 was
97.80% idle. Sampling can miss short jobs. Affinity cannot exclude
contention on a shared host.

The load columns record the first three fields of `/proc/loadavg`.
We counted `java` and build processes in `ps -e -o comm=` output
(`rustc`, `cargo`, `kotlinc`, `javac`, `cc1`, `clang`, `gcc`, `g++`,
`cc1plus`, `ld`, `rust-lld`). For each CPU line in `/proc/stat`, idle
is field 5 and total sums fields 2–9. Divide the change in idle by the
change in total from the first to last sample.

## Reproduce

From the repository root, replay the saved tables and inspect every
paired change with Python 3.14.9 and Bash 5.3.9.

```bash
set -eo pipefail
bench=examples/bench-jni-storage
here=$bench/layout/repeat
bash "$here/tables.sh" | diff -u "$here/tables.md" -
python3 -B "$bench/summarize.py" --pairs "$here/direct.csv"
python3 -B "$bench/summarize.py" --late --pairs "$here/direct.csv"
```

For fresh measurements use a new directory, both commits in Git, cached
dependencies and an idle CPU 4. We used Rust and Cargo 1.93.0
(`x86_64-unknown-linux-gnu`, LLVM 21.1.8), Kotlin/JVM 2.1.0, Temurin
17.0.21.1+2, Git 2.53.0, GNU tar 1.35, GNU sed 4.9 and taskset 2.41.3.
The [layout runner](../run.sh) uses `git archive`, the same
[saved lock](../../B.lock.snapshot), `CARGO_INCREMENTAL=0` and
`cargo build --locked --offline --release -p perftest-kotlin` for both
builds. It compares the generated sources, probes both layouts and runs
checked JNI before timing. It checks hashes throughout the comparison.

```bash
out=target/repeat
bash "$bench/layout/run.sh" "$out" --direct-only
diff -u "$here/layout.csv" "$out/layout.csv"
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$bench/summarize.py" "$out/direct/results.csv"
python3 -B "$bench/summarize.py" --late "$out/direct/results.csv"
```

[SHA-256 hashes](sha256.txt) identify the seven artifacts under the run
directory. All five jars matched the [earlier hashes](../sha256.txt).
Both native hashes differed. Build paths can affect native binaries.

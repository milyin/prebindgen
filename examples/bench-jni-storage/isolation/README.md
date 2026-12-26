# Does the JNI text batch slowdown persist on its own?

**The mixed workload reproduced the loss. The isolated result remains
unresolved.** Integrated develop took longer in all 32 mixed rounds and
26 of 32 isolated rounds. In isolation both launch orders pointed toward
a smaller percentage loss, but the first interval included zero. Using
only batches 3–9 moved that lower bound just above zero. The primary
analysis keeps all nine batches. The null control remained unresolved
in both workloads and both analyses.

| Time per 16 text rows | Series 1 change % [interval] | Series 2 change % [interval] |
| --- | ---: | ---: |
| Mixed | +4.27 [+2.60, +5.85] | +4.39 [+2.66, +6.06] |
| Mixed, batches 3–9 | +4.06 [+2.50, +5.56] | +4.45 [+2.95, +5.91] |
| Callback only | +1.27 [−0.45, +2.04] | +1.52 [+0.98, +2.26] |
| Callback only, batches 3–9 | +1.42 [+0.07, +2.23] | +1.51 [+0.77, +2.70] |

[Full results](tables.md) include order effects and same-build noise.
The workloads have different absolute costs. For example, A’s text
medians were about 1.61 µs mixed and 3.82–3.85 µs isolated. The shorter
isolated JVM workload also changes allocation, compilation history and
storage reuse. Comparing percentages alone cannot establish that the
preceding writes or reads caused the difference. The [stage timings](#separate-diagnostic)
also leave the cause open.

## What changed between workloads

[The earlier comparison](https://github.com/milyin/prebindgen/blob/5eb1011cc6b9a5826716667498e47a9e1a361a74/examples/bench-jni-storage/integrated/README.md)
measured a 6.12% and 5.06% increase in time to deliver 16 text rows.
[Issue 1132](https://github.com/milyin/prebindgen/issues/1132) asks whether
that loss repeats when the callback runs alone. Both workloads here use
the same [four artifacts](sha256.txt), one matched JAR and library per
revision. Each JAR includes both entry modes.

| CSV ID | Develop revision | Earlier build ID |
| --- | --- | --- |
| A | [Pre-fix](https://github.com/milyin/prebindgen/tree/2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0) | B |
| B | [Integrated](https://github.com/milyin/prebindgen/tree/10ab1731e6b995e087aa0b46139533c03d6bf5a3) | D |

* [Mixed](mixed.csv) runs the original [caller](../Bench.kt). For each
  label in each pass it times take, get and retained item delivery
  (16,000 calls each), then slice write, vector read and retained batch
  delivery (1,000 calls each). It reuses one storage.
* [Callback only](batch.csv) runs [a separate loop](Batch.kt) in fresh
  JVMs. It fills two storages once before warmup, one per label. This
  allows alternating labels without intervening setters or reads. One
  retained batch handler serves both storages.
* Both use the same 16 rows indexed 0–15 with either a null label or
  `"hello, payload"` on every row. Each timed callback loop makes 1,000
  public `storageCallbackVec` calls. The handler adds the delivered list
  size to a running sum. Registration, seeding, checks and close stay
  outside timing. The expected sums including warmup are 52,288,000 for
  mixed (also counts reads and items) and 608,000 for callback only.

Both builds use the shipped handlers and the same [lock](../B.lock.snapshot).
Their release-generated bindings matched their respective snapshots.
The generated Kotlin functions for batch registration and dispatch
and the two corresponding Rust entry points matched byte for byte
between revisions. The [earlier comparison script](https://github.com/milyin/prebindgen/blob/5eb1011cc6b9a5826716667498e47a9e1a361a74/examples/bench-jni-storage/integrated/check.sh)
shows the extraction under the earlier IDs. A’s library matched its
[archived hash](https://github.com/milyin/prebindgen/blob/5eb1011cc6b9a5826716667498e47a9e1a361a74/examples/bench-jni-storage/integrated/sha256.txt).
B’s differed. Native binaries can include build paths. Both new JARs
include the isolation code.

## Reproduction

Run from the repository root with both commits, cached Cargo dependencies,
GNU tar and sed, Bash and CPU 4 available. Use a fresh destination and
default release profiles. This run used Linux 7.0.0-56-generic x86-64,
Intel Core i7-7700K (eight logical CPUs), Rust and Cargo 1.93.0, Kotlin
2.1.0, Temurin 17.0.21.1+2 and Python 3.14.9. Put the tools on PATH.
Finish all builds before starting the sequential comparisons.

```bash
bench=examples/bench-jni-storage
here=$bench/isolation
out=target/isolation
bash "$here/build.sh" "$out"
python3 -B "$bench/measure.py" "$out"
python3 -B "$bench/measure.py" --batch-only "$out"
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$bench/summarize.py" "$out/results.csv"
python3 -B "$bench/summarize.py" --batch-only "$out/batch.csv"
```

[build.sh](build.sh) builds clean archives offline with incremental
compilation disabled. It adds dispatch for the extra modes only to the
benchmark copies. Before each schedule [measure.py](../measure.py)
runs both builds with `-Xcheck:jni` and requires only `OK`. The original
checks cover ordered rows, mixed labels, replacement, repeated delivery,
input reuse, clear and closed handles. The added check compares every
field in four deliveries from the two preseeded storages in null, text,
text, null order. This checks visible cleanup, without counting leaks.

## Separate diagnostic

**The diagnostic could not identify the cause.** The late-batch result
prompted a separate run. Native text packing took about 385–390 ns per
call. Its paired changes were −2.02% and −0.37%, with both intervals
crossing zero. Kotlin text decoding took about 2.64–2.74 µs. It improved
by 2.74% and 1.81% in the instrumented run, with both orders agreeing.
Both stage classifications held for batches 3–9.

The instrumented text call as a whole changed by −1.43% and −1.49%.
The second interval crossed zero. Even the signs of those estimates
differ from the original isolated run. The data cannot assign the mixed
slowdown to packing, decoding or the unmeasured steps. For null labels,
the apparent packing gain became inconclusive in batches 3–9. Null
decoding and total time remained unresolved.

A fresh pair of
[diagnostic builds](diagnostic-sha256.txt) ran the callback-only schedule.
[Instrumentation](instrument.py) modifies copies of the matching snapshots
in the two benchmark archives. The Rust clock spans writer creation,
row and text packing and the final range write. It stops before the JNI
byte array allocation and copy. The Kotlin clock starts before reader
creation and stops once the decoded list is ready, before the user handler.

Each callback contributes a duration to each of two counters. Each emits
one sum per 1,000 calls, outside the two measured regions. The
[runner](diagnostic.py) verifies both streams against the pass order and
the enclosing time. [Packing](pack.csv), [decoding](decode.csv) and
[whole-call totals](total.csv) share launches. The totals include clock,
counter and output overhead. The stage times omit the JNI transfer,
dispatch, handler, locks and cleanup. Instrumentation can change code
layout, compilation and allocation behavior. The diagnostic cannot
partition the original timings by subtraction.

```bash
probe=target/probe
bash "$here/build.sh" "$probe" diagnostic
python3 -B "$here/diagnostic.py" "$probe"
(cd "$probe" && sha256sum -c sha256.txt)
```

## Replay

The mixed output is saved here as `mixed.csv`. The CSVs record the
launch order, sink, nine elapsed totals in ns and median ns per call for
every case and JVM. To validate and replay the archived samples, run

```bash
bench=examples/bench-jni-storage
here=$bench/isolation
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for range in '' --late; do
    python3 -B "$bench/summarize.py" --pairs $range "$here/mixed.csv"
    for file in batch pack decode total; do
        python3 -B "$bench/summarize.py" --pairs $range --batch-only "$here/$file.csv"
    done
done
```

The [fixed protocol](../README.md#protocol-fixed-before-timing) applies
separately to each workload. Both series have 16 rounds alternating ABBA
and BAAB, starting in opposite orders. Each launch uses a fresh JVM on
CPU 4, G1, a fixed 256 MiB heap, two active processors and `-Xbatch`
without checked JNI. Ten warmups precede nine measured passes, alternating
null-first and text-first starting with null. Hashes are checked at each
round and after each schedule.

The mixed and callback-only schedules ran sequentially for 128 fresh
JVMs each, covering 13,824 and 2,304 timed batches respectively. The
diagnostic ran afterward in 128 more JVMs for 2,304 batches. Each pair
of builds passed checked JNI before timing. A process check roughly
once a second found no competing build or second JVM in 251 samples
during the two main schedules and 42 during the diagnostic. Sampling
can miss short jobs. These are measurements on one shared host.

Each round averages the two adjacent log ratios of B/A JVM medians.
[Tables](tables.md) report the median and ranks 4 and 13 as percentage
changes in time. A loss requires both intervals above zero and positive
medians for both launch orders in both series. A gain reverses the signs.
The sign intervals assume independent rounds with a common continuous
median and apply per case. The separate batches 3–9 analysis checks
sensitivity to early passes. All observations, including outliers, remain
in the primary analysis.

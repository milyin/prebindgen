# JNI storage after all three changes

**All 12 cases improved against 0.5.1 on this host.** Against pre-fix
develop, six improved, five remain unresolved and one slowed down.
Delivering 16 text rows to a retained batch handler took 6.12% and
5.06% longer. Keep that case for a focused follow-up.

Paired changes in time per public call, in percent, shown separately
for series 1 / 2. Negative means faster. [Full tables](tables.md)
include intervals, both launch orders, same-build noise and the
batches 3–9 check.

| Case | vs 0.5.1 | Result | vs pre-fix develop | Result |
| --- | ---: | --- | ---: | --- |
| take-null | -19.18 / -19.87 | gain | -24.61 / -24.05 | gain |
| take-text | -58.25 / -58.19 | gain | -56.47 / -55.89 | gain |
| get-null | -9.24 / -6.80 | gain | +0.24 / +0.25 | unresolved |
| get-text | -15.21 / -13.28 | gain | -0.40 / -0.57 | unresolved |
| item-null | -17.86 / -17.14 | gain | -18.37 / -17.63 | gain |
| item-text | -18.80 / -17.70 | gain | -5.15 / -5.68 | gain |
| slice-null | -12.86 / -11.24 | gain | -97.70 / -97.65 | gain |
| slice-text | -43.52 / -43.95 | gain | -80.83 / -80.99 | gain |
| vector-null | -81.16 / -80.78 | gain | +2.03 / +2.36 | unresolved |
| vector-text | -66.06 / -65.83 | gain | +0.86 / +1.00 | unresolved |
| batch-null | -85.16 / -84.56 | gain | -1.72 / -0.73 | unresolved |
| batch-text | -79.29 / -79.03 | gain | +6.12 / +5.06 | loss |

## What repeated

* Against 0.5.1 the 16-row slice took 301–307 ns with no labels and
  4.47–4.54 µs with text. Both take and item delivery improved for
  both labels. The null item intervals were [−19.35, −16.59]% and
  [−19.12, −16.33]%. All 12 gains held using batches 3–9 alone.
* Against pre-fix develop, take, slice and null item gains held in
  the later batches. The text item gain became unresolved. Its
  second interval widened to [−7.63, +9.36]%, with a −5.10% estimate.
  Both single reads, both vector reads and null batch delivery were
  unresolved in both analyses. In particular, text get and text
  vector get each had two intervals crossing zero.
* Null vector reads warrant a separate check. All four launch-order
  medians were positive. Series 1 gave +2.03% [+0.14, +4.28] and
  series 2 gave +2.36% [−0.06, +3.85]. With batches 3–9, only the
  second interval excluded zero. Neither analysis establishes a loss
  or equivalence.
* **Text batch delivery** rose from 1,603 to 1,692 ns and from 1,616
  to 1,713 ns against pre-fix develop. The intervals were [+4.81,
  +20.94]% and [+1.01, +9.69]%. Both orders agreed. The later batches
  still showed +5.65% and +6.40%. This also appeared in the
  [slice-only repeat](../slice/repeat/README.md#other-operations).
  The integrated path still took about 79% less time than 0.5.1.

The two generated batch functions in Kotlin and both corresponding Rust
entry points matched byte for byte between pre-fix and integrated builds.
The timings include the rest of the runtime, code layout, JIT compilation
and the other cases in the same JVM. They cannot assign the loss to a
particular change. A focused repeat could isolate the 16-row callback
with the same artifacts, retaining null as a control, then compare
packing and Kotlin decoding if the text loss persists.

## Builds and checked JNI

[Issue 1126](https://github.com/milyin/prebindgen/issues/1126) asks how
the three merged changes perform together. The measured revisions are

| ID | Source | Storage lock |
| --- | --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | [A](../A.lock.snapshot) |
| B | [Pre-fix develop](https://github.com/milyin/prebindgen/tree/2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0) | [B](../B.lock.snapshot) |
| D | [Integrated develop](https://github.com/milyin/prebindgen/tree/10ab1731e6b995e087aa0b46139533c03d6bf5a3) | [B](../B.lock.snapshot) |

D is the first develop merge containing [packed slices](https://github.com/milyin/prebindgen/pull/1120),
[single-row writes](https://github.com/milyin/prebindgen/pull/1122) and
[guarded callbacks](https://github.com/milyin/prebindgen/pull/1121).
The next merge changed only migration documentation and scripts.
The [storage fixture](../../perftest-flat/src/labelled_storage.rs)
is identical in B and D. Both use the shipped handlers. Each archive
uses the same [caller](../Bench.kt), with the original import and
closed-state adjustments in [compile.sh](../compile.sh).

[Release output checks](check.sh) matched D's generated Rust and Kotlin
to its committed snapshots. The generated files show all three paths
in the same build.

* [Kotlin](https://github.com/milyin/prebindgen/blob/10ab1731e6b995e087aa0b46139533c03d6bf5a3/examples/perftest-kotlin/generated/kotlin/io/prebindgen/perftest/labelled/Functions.kt#L34-L69)
  snapshots and packs the list. [Rust](https://github.com/milyin/prebindgen/blob/10ab1731e6b995e087aa0b46139533c03d6bf5a3/examples/perftest-kotlin/generated/bindings.rs#L627-L752)
  decodes the bytes, boxes present labels and passes `as_slice()` to
  the borrowed setter. Storage still clones the slice.
* The [item handler](https://github.com/milyin/prebindgen/blob/10ab1731e6b995e087aa0b46139533c03d6bf5a3/examples/perftest-kotlin/generated/bindings.rs#L1402-L1485)
  uses `with_text_arg` and `CallbackText::new`. The [guard](../../../prebindgen-jni-runtime/src/callback.rs)
  holds a present local string through invocation. Absence owns no local.
* The [JNI declarations](https://github.com/milyin/prebindgen/blob/10ab1731e6b995e087aa0b46139533c03d6bf5a3/examples/perftest-kotlin/generated/kotlin/io/prebindgen/perftest/JNINative.kt#L12-L18)
  show `HandleValidationFailure.Companion` on both row writes alongside
  the slice's byte array and length. Take still moves the five-field row.

Before timing, all three callers printed `OK` under `-Xcheck:jni`.
They checked mixed labels, order, repeated reads and replacement, input
reuse, clear, delivery counts and closure of both handlers and storage.
D also passed the [shipped tests](../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
against its release library. These covered 5,000 ordered rows, empty and
Unicode text, invalid frames, stale owners, reentrant write recovery and
20,000 retained deliveries. The two expected exceptions on null and
text rows were reported and cleared. The same owners delivered the rest
and a second pass in order. No checked JNI warnings appeared. Closed
flags and recovery checks do not count native allocations.

## Reproduction

Run from the repository root with these commits and cached dependencies,
a fresh destination, Bash, GNU tar and sed, and CPU 4 available. The host
ran Linux 7.0.0-56-generic x86-64 on an Intel Core i7-7700K with eight
logical CPUs, Rust and Cargo 1.93.0, Kotlin 2.1.0, Temurin 17.0.21.1+2
and Python 3.14.9. Put those tools on PATH. Leave Cargo profiles at
their defaults and run without other builds or benchmarks.

```bash
bench=examples/bench-jni-storage
here=$bench/integrated
bash "$here/run.sh" target/integrated
```

[run.sh](run.sh) uses fresh git archives, `CARGO_INCREMENTAL=0` and
`cargo build --locked --offline --release -p perftest-kotlin` for
each revision. [prepare.sh](prepare.sh) uses separate clean worktrees
and the [saved fixture locks](../take/prepare-controls.sh) for owned
and scalar calls. It checks each lock after the offline release build.
[measure.sh](measure.sh) runs the suites sequentially. The [hashes](sha256.txt)
identify the actual jars and shared libraries, relative to the output
directory. Native builds can embed build paths.

To replay the archived samples without rebuilding, run

```bash
bench=examples/bench-jni-storage
here=$bench/integrated
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for file in "$here/baseline.csv" "$here/direct.csv"; do
    python3 -B "$bench/summarize.py" "$file"
    python3 -B "$bench/summarize.py" --pairs "$file"
    python3 -B "$bench/summarize.py" --late "$file"
done
```

## Interpretation

The [fixed protocol](../README.md#protocol-fixed-before-timing) applies
to each storage comparison separately. In [baseline.csv](baseline.csv)
CSV A is 0.5.1, in [direct.csv](direct.csv) CSV A is pre-fix develop.
CSV B is always integrated. The same D artifacts ran in fresh JVMs for
both comparisons. Each file has 128 JVMs and 13,824 measured batches.
Each JVM ran pinned to CPU 4 with G1, a fixed 256 MiB heap, two active
processors and `-Xbatch`, with checked JNI off for timing. The caller
ran ten warmup passes then nine measured passes, alternating label order.
A batch covers 16,000 one-row calls or 1,000 calls of 16 rows each.
Registration, seeding, put verification and cleanup stay outside timing.

Each series has 16 rounds alternating ABBA and BAAB. Series two reverses
the initial order. Each round averages two adjacent log ratios of JVM
medians. [Tables](tables.md) show the series median and ranks 4 and 13
transformed to percent. A loss requires both intervals above zero and
both order medians positive in both series. A gain requires the reverse.
Everything else stays unresolved. The intervals assume independent
rounds with a common continuous median. Coverage applies per case,
without a simultaneous guarantee across cases. No observations were
trimmed or pooled. The batches 3–9 tables check sensitivity to warmup.

## Separate write and scalar controls

[Controls.kt](../take/Controls.kt) mixes take, shared row replacement
(`read`), scalar echo and a scalar read through a shared owner. The
[runner](../take/controls.py) uses `--matched` to omit the historical
configuration C. Combining D's jars with B's native library would mix
incompatible slice signatures. Both directions of each pair still occur
in every round. The schedule alternates ABDDBA and DBAABD, starting
in reverse order in series two. Each series has 16 rounds. The three
builds passed checked JNI before the 192 timed JVMs. The caller uses
16,000 row calls or 160,000 scalar calls per batch, ten warmups and
nine measured passes. [Raw totals](controls.csv) include both repeats.

* Against 0.5.1 both shared puts improved, by 13.92% / 20.08% for
  null and 55.41% / 56.36% for text. Both takes and the shared scalar
  read also improved. Scalar echo was unresolved.
* Against pre-fix develop shared text input improved by 54.35% /
  55.01%. Text take improved too. Both null puts and both scalars
  were unresolved. Median absolute repeat variation reached 22.71%
  for one 0.5.1 null shared-write series. This different workload and
  spacing between paired JVMs limit comparisons with the storage suite.
* The [isolated scalar read](shared.csv) also remained unresolved
  against pre-fix develop. It changed by +1.57% [−1.40, +4.14] and
  +0.28% [−3.84, +1.72]. [shared.py](../take/shared.py) ran the same
  scalar jars with each native library for two series of 16 balanced
  rounds after checked JNI.

## Owned input, output and echo

The [owned fixture](../../bench-callbacks/flat.rs) uses optional strings
and different Rust work. It checks other conversions separately from
the borrowed slice. Checked JNI passed for each build and D printed
`INPUT OK` for [CheckInput.kt](../../bench-callbacks/CheckInput.kt).

The [directional](directions.json) and [ordinary call](calls.json)
rotations each used six fresh JVMs per build on CPUs 0–3. Each round
starts one place later in main (A), develop (B), integrated (D) order.
Each JVM ran ten warmups and nine batches of 5,000 16-row calls per
listed case. The JSON files preserve the hashes, samples in ns per call,
JVM medians, ranges and additional scalar and single-record calls.
These are medians of JVM medians in ns per 16 rows.

| Case | 0.5.1 | Pre-fix develop | Integrated |
| --- | ---: | ---: | ---: |
| Input null | 311.75 | 290.08 | 282.28 |
| Input text | 6462.87 | 2066.00 | 2131.08 |
| Output null | 3373.58 | 684.69 | 688.53 |
| Output text | 7598.10 | 2097.59 | 2102.37 |
| Echo null | 3460.55 | 1097.00 | 961.70 |
| Echo text | 13620.73 | 4777.31 | 4374.90 |

All six integrated medians were lower than 0.5.1. Text input and both
outputs had higher medians than pre-fix develop. The ranges overlap for
all six comparisons with pre-fix develop. For example, text input ranged
from 1,933 to 2,215 ns before and 2,009 to 2,478 ns after. These short
rotations leave the direction open.

## Limits

All measured suites ran sequentially after compilation. In 331 process
samples at two-second intervals, the monitor saw no Rust or Kotlin
compiler, Cargo build or second JVM. Sampling can miss short jobs.
This was a shared host. Pinning leaves contention possible on the same
core and its sibling. Median absolute same-build variation across the
two storage comparisons ranged from 0.86% to 6.91%. One integrated text
get repeat moved 98.32%. The results describe these binaries, labels
and workloads on one machine. They do not establish release readiness.

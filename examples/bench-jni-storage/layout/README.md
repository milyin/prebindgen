# JNI storage after sharing the five-field record with C

**All 12 cases improved against 0.5.1.** Against develop immediately
before `#[repr(C)]`, only replacing 16 rows without labels met the
loss rule. It took **2.84% and 2.79% longer**. This result is sensitive
to the early batches. The other 11 comparisons were unresolved.

The [independent repeat](repeat/README.md) compares just the two develop
builds, with unlabelled slice puts as primary and text as the control.
The [confirmation](confirmation/README.md) and [isolated runs](isolation/README.md)
compare text puts, text vector reads and unlabelled batch callbacks.

Changes below are paired percentages of time per public call in series
1 / 2. Negative means faster. [Full results](tables.md) include times,
intervals, launch orders, same-build noise and the batches 3–9 analysis.

| Case | vs 0.5.1 | Result | vs develop before `repr(C)` | Result |
| --- | ---: | --- | ---: | --- |
| take-null | -20.17 / -19.47 | gain | -0.12 / -0.34 | unresolved |
| take-text | -56.48 / -58.87 | gain | +1.13 / -0.88 | unresolved |
| get-null | -7.13 / -8.22 | gain | +1.49 / -1.74 | unresolved |
| get-text | -14.47 / -16.41 | gain | +1.46 / -0.32 | unresolved |
| item-null | -17.37 / -18.68 | gain | +1.16 / +1.02 | unresolved |
| item-text | -18.99 / -19.59 | gain | +0.90 / -0.79 | unresolved |
| slice-null | -9.02 / -9.15 | gain | +2.84 / +2.79 | loss |
| slice-text | -43.14 / -45.05 | gain | +0.98 / +0.12 | unresolved |
| vector-null | -81.06 / -81.04 | gain | +1.71 / +1.92 | unresolved |
| vector-text | -65.37 / -66.97 | gain | +0.62 / +0.36 | unresolved |
| batch-null | -83.91 / -83.96 | gain | +5.43 / +1.20 | unresolved |
| batch-text | -78.37 / -79.97 | gain | -0.61 / -0.16 | unresolved |

Against 0.5.1, the gains held for batches 3–9 alone. Replacing a
16-row slice took 312–314 ns with null labels and 4.49–4.62 µs with
text. Single-row gets had the smallest gains for each label.
Null vector reads took about 81% less time and retained text batch
delivery took 78–80% less.

## Comparison with develop before the layout change

**Follow up on the null slice.** Median times rose from 305 to 313 ns
and from 303 to 310 ns. In each series 13 of 16 rounds were slower.
Both order medians were positive in both series. The intervals were
[+0.002721, +9.51]% and [+0.54, +6.17]%. The first lower bound
[rounds to +0.00%](tables.md#null-slice-lower-bounds-against-develop-before-reprc)
in the standard tables.

Using batches 3–9, the estimates were +2.12% [−0.06, +4.08] and
+3.13% [−0.06, +6.34]. Only 12 rounds per series were slower. All 12
cases were unresolved in this analysis. A focused repeat could check
the unlabelled slice with text as a control, then time native slice
cloning separately if the loss persists. The end-to-end measurements
cannot assign the change to stride, copying, JNI conversion or JIT
behavior.

* **Null vector reads** changed by +1.71% [−3.05, +6.74] and +1.92%
  [−3.18, +7.14]. Both orders pointed up in both series, including
  batches 3–9. All four intervals crossed zero.
* **Text batch delivery** changed by −0.61% [−1.41, +1.19] and −0.16%
  [−2.93, +0.48]. Batches 3–9 gave −0.44% and −0.10%. The
  [earlier mixed loss](../isolation/README.md) used a control from
  before the three JNI changes. Both develop builds here already
  include those changes. This comparison leaves the effect of the
  layout change unresolved and cannot settle that earlier loss.
* Null batch delivery also remained unresolved. Its +5.43% and +1.20%
  estimates had intervals crossing zero and same-build median variation
  as high as 11.20%. Unresolved cases do not establish equivalence.

## What changed

[Issue 1143](https://github.com/milyin/prebindgen/issues/1143) compares
the same integrated build D with two controls. The letters below name
build directories. In each CSV, A means the control and B means D.

| Build | Clean archive | Lock | Samples against D |
| --- | --- | --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) | [A](../A.lock.snapshot) | [baseline.csv](baseline.csv) |
| B | [develop before the change](https://github.com/milyin/prebindgen/tree/ce7083398beb91c7e33dbef0dad175551206bb24) | [B](../B.lock.snapshot) | [direct.csv](direct.csv) |
| D | [develop with the shared layout](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938) | [B](../B.lock.snapshot) | both |

[The probe](layout.rs) links to each release build of `perftest-flat`
and uses Rust's `size_of`, `align_of` and `offset_of!`. Both copies of
the crate in each build agreed. [All values](layout.csv) are bytes on
`x86_64-unknown-linux-gnu`.

| Native record | Size | Alignment | id | seq | value | flag | label |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A · `Payload` | 40 | 8 | 0 | 8 | 16 | 24 | 32 |
| B · `LabelledPayload` | 32 | 8 | 0 | 24 | 8 | 28 | 16 |
| D · `LabelledPayload` | 40 | 8 | 0 | 8 | 16 | 24 | 32 |

The stride grew 25% on develop. Sixteen consecutive rows occupy 640
bytes instead of 512, excluding the label allocations. This measures
array footprint. It does not measure bytes copied or time spent cloning.
The layout without `repr(C)` can vary with the Rust build.

[Source checks](check.sh) compared each build's generated Rust and
Kotlin with its own committed snapshots. The 0.5.1 generator writes
back into its source tree, so the comparison uses another archive of
the original files. In 0.5.1 [Kotlin](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/generated/io/prebindgen/perftest/storage.kt#L136-L190)
pushes each input row into a temporary native vector. Vector reads and
batch delivery use a [per-row fold](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/src/generated_bindings.rs#L754-L899).

Across the two develop builds the complete release output matched
byte for byte (`bindings.rs` and 25 Kotlin files). Both use the shipped
callbacks. [Kotlin](https://github.com/milyin/prebindgen/blob/7e4f562ffddeed5187ff8264a66b03ace9e9d938/examples/perftest-kotlin/generated/kotlin/io/prebindgen/perftest/labelled/Functions.kt)
packs slice input and decodes vector reads and batch callbacks using
the same bulk frame layouts. [Rust](https://github.com/milyin/prebindgen/blob/7e4f562ffddeed5187ff8264a66b03ace9e9d938/examples/perftest-kotlin/generated/bindings.rs#L695-L752)
builds native rows, boxes present labels and borrows the slice.
[Storage](https://github.com/milyin/prebindgen/blob/7e4f562ffddeed5187ff8264a66b03ace9e9d938/examples/perftest-flat/src/labelled_storage.rs#L32-L52)
still clones it. The fixture diff in those paths adds `#[repr(C)]`
and updates a comment.

## Checked JNI

Before timing, all three callers printed `OK` under `-Xcheck:jni`.
They checked mixed Unicode, empty and absent labels, row order,
replacement, repeated reads and delivery, input reuse, clear, empty
batches and closure of the storage and both handlers.

[Recovery.kt](Recovery.kt) also printed `RECOVERY OK` on all three.
The retained item handler deliberately threw on the first absent label
and then on `"café"`. Both expected failures appeared in each log.
The same handler completed the four rows and delivered them again in
order. The stored rows survived and both owners closed. This check
compiled separately from the timed caller.

D also passed the [shipped storage tests](../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
via [integrated/check.sh](../integrated/check.sh), including malformed
frames, reentrant write recovery and 20,000 retained item deliveries.
There were no checked JNI warnings. These checks cover owner state
and reuse without counting native allocations.

## Reproduce

Run from the repository root with the three commits present and
dependencies cached. The host ran Linux 7.0.0-56-generic x86-64 on
an Intel Core i7-7700K with eight logical CPUs. Use Rust and Cargo
1.93.0, Kotlin/JVM 2.1.0, Temurin 17.0.21.1+2, Python 3.14.9, Bash,
GNU tar and sed. Use default release profiles, a fresh destination,
CPU 4 available and no concurrent builds or benchmarks.

```bash
bench=examples/bench-jni-storage
here=$bench/layout
out=target/layout
bash "$here/run.sh" "$out"
diff -u "$here/layout.csv" "$out/layout.csv"
(cd "$out" && sha256sum -c sha256.txt)
for pair in baseline direct; do
    python3 -B "$bench/summarize.py" "$out/$pair/results.csv"
    python3 -B "$bench/summarize.py" --late "$out/$pair/results.csv"
done
```

[run.sh](run.sh) uses `git archive`, `CARGO_INCREMENTAL=0` and
`cargo build --locked --offline --release -p perftest-kotlin` for each
revision. It checks each lock, compiles the [common caller](../Bench.kt)
with the [original imports and closed-state accessor](../compile.sh)
for that API, and runs all correctness checks before timing. The
[hashes](sha256.txt) identify the actual artifacts relative to the run
directory. Build paths may affect native hashes.

To validate the saved measurements and regenerate the tables without
building, run

```bash
bench=examples/bench-jni-storage
here=$bench/layout
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for file in "$here/baseline.csv" "$here/direct.csv"; do
    python3 -B "$bench/summarize.py" --pairs "$file"
done
```

## Protocol and limits

Both comparisons used the [mixed protocol](../README.md#protocol-fixed-before-timing)
and [integrated decision rule](../integrated/README.md#interpretation).
The same D jar and library ran against each control. Each CSV contains
128 fresh JVMs and 13,824 measured batch totals. The [runner](../measure.py)
uses CPU 4, G1, a fixed 256 MiB heap, two active processors and
`-Xbatch`, with checked JNI off for timing. Each JVM alternates absent
and `"hello, payload"` labels over ten warmup and nine measured passes.
Each pass times take, get and retained item delivery (16,000 calls
each), then slice, vector read and retained batch delivery (1,000 calls
of 16 rows each) per label. Setup, seed, put verification and cleanup
stay outside timing.

Each series alternates ABBA and BAAB for 16 rounds, starting ABBA in
series one and BAAB in series two. The [summary](../summarize.py)
takes each JVM's median ns per call, averages the adjacent pairs'
log time ratios in each round and reports the median and ranks 4
and 13 of the round scores transformed to percent. A loss requires
both intervals above zero and positive medians for both orders in
both series. A gain requires the reverse. All other cases remain
unresolved. We kept both repeats and all outliers. Batches 3–9
test sensitivity to early batches. Under independent rounds with a
common continuous median, coverage is 97.87% per series, at least
95% for both series of a case together, with no simultaneous guarantee
across cases.

The two comparisons ran sequentially after compilation. A process
check every two seconds during timing found no competing build or
second JVM in 200 samples. Sampling can miss short jobs. CPU affinity
leaves room for contention on a shared host. Median absolute changes
between same-build repeats ranged from 0.75% to 11.20% across the
primary tables. One integrated text get repeat changed by 101.02%.
These results describe this host, workload and toolchain.

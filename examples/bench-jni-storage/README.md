# JNI storage with optional boxed labels

**Develop took about 49 times as long to replace 16 unlabelled rows and
3.37 times as long with `"hello, payload"` on every row.** The null case
rose from about 0.25 to 12.3 µs per call. The text case rose from about
6.5 to 21.8 µs. This is the borrowed slice path. The earlier
[owned vector comparison](../bench-callbacks/balanced.md) exercises
different input conversion and Rust work.

Both series also found slower one-row take with either label (about
9% without and 5% with text), and slower retained item delivery without
a label (12–13%). With text the same delivery was 3–4% faster.
Single gets improved by 5–10%, vector gets by 75–82% and retained
batch deliveries by 83–84%. These are separate comparisons on one
host. Keep the five losses for separate investigation and matched
reruns, starting with the [slice conversion](#what-crosses-the-boundary).
No generator changes or release certification here.

[After the shared getters were inlined](getters/README.md), all four
reads still beat 0.5.1. Against the preceding develop build, reading
16 unlabelled rows took about 2% longer and taking one text row took
about 3% longer in the mixed caller. In the [fresh mixed and isolated
runs](getters/isolation/README.md), neither loss repeated. Both operations
beat 0.5.1 in isolation with either label setting.

In the [retained item callback study](getters/isolation/item/README.md),
the mixed slowdown for unlabelled delivery did not repeat. Both labels
beat 0.5.1 in mixed calls and alone. Against preceding develop, the mixed
vector and text replacement losses reappeared.

[Varying the two hints independently](getters/isolation/hints/README.md)
showed faster unlabelled single reads with the single-row hint. Neither
hint consistently slowed vector reads or text replacement. With both
hints versus neither, text replacement met the loss rule only over
batches 3–9.

The [isolated release comparison](slice/isolated/README.md) shows why
mixed storage calls missed a slowdown in unlabelled slice writes. It
measures the bounded Kotlin writer against 0.5.1 and unchanged develop.

The [shared record comparison](layout/README.md) measures the JNI
storage cases after `LabelledPayload` gained `#[repr(C)]`, against
0.5.1 and the immediately preceding develop revision.

See the [combined storage measurements](integrated/README.md) for the first
integrated build with packed slices, guarded item callbacks and faster
single-row writes, compared with both 0.5.1 and pre-fix develop.

See the [borrowed slice follow-up](slice/README.md) for the packed input change,
then the [native buffer comparison](slice/recovery/README.md) for the
null-label gap and the other storage controls.
The [repeat after Kotlin naming changes](slice/repeat/README.md) compares
current develop and the updated slice branch on a second host.

## Measurements

The [protocol commit](https://github.com/milyin/prebindgen/commit/9ec02df601d10ae44a8ecde21aae910648730cbe)
preceded the first timed launch. [Raw data](results.csv) cover 128
fresh JVMs and 13,824 measured batches. Each row has the launch position,
calls per batch, final JVM sink (52,288,000 including warmups), nine
elapsed nanosecond totals and their median divided by calls. Per case
and build this gives 9,216,000 measured calls for a single row or
576,000 for 16 rows. [summarize.py](summarize.py) checks schedule,
counts, sinks and medians. Use `--pairs` for both adjacent changes and
the combined score in each round.

A and B are medians across 32 JVM medians per series in ns per complete
call. Positive paired change means develop took longer. AB and BA split
the paired changes by launch order. Repeat columns show the median
(maximum) of `100 × |second / first − 1|` for the same build within
rounds. The result uses both runs for that case.

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.84 | 31.43 | +8.85 [+5.71, +13.76] | +8.19 | +8.73 | 1.39 (16.23) | 1.40 (49.99) | loss |
| take-null | 2 | 28.67 | 31.16 | +9.53 [+7.76, +11.31] | +8.73 | +9.59 | 0.71 (34.24) | 2.45 (14.14) | loss |
| take-text | 1 | 372.63 | 389.27 | +4.47 [+3.23, +6.14] | +4.78 | +5.22 | 2.41 (31.62) | 1.23 (11.15) | loss |
| take-text | 2 | 365.67 | 384.13 | +5.30 [+4.44, +6.78] | +5.56 | +5.43 | 1.59 (3.94) | 1.24 (4.62) | loss |
| get-null | 1 | 169.18 | 160.31 | -5.20 [-6.49, -3.48] | -6.41 | -4.56 | 1.10 (20.93) | 1.26 (9.49) | gain |
| get-null | 2 | 166.21 | 158.66 | -4.96 [-5.49, -4.29] | -4.94 | -4.45 | 1.47 (3.93) | 1.42 (6.72) | gain |
| get-text | 1 | 420.48 | 379.84 | -9.60 [-10.82, -8.51] | -9.95 | -9.79 | 0.81 (42.54) | 1.34 (6.42) | gain |
| get-text | 2 | 419.02 | 377.72 | -9.92 [-11.33, -8.62] | -10.40 | -9.86 | 1.10 (4.56) | 1.30 (5.30) | gain |
| item-null | 1 | 153.70 | 173.40 | +12.39 [+11.09, +15.06] | +12.38 | +12.84 | 1.17 (27.99) | 1.17 (9.35) | loss |
| item-null | 2 | 151.17 | 171.66 | +13.16 [+12.44, +15.26] | +13.81 | +12.56 | 0.94 (5.19) | 1.01 (8.20) | loss |
| item-text | 1 | 413.16 | 399.68 | -3.16 [-3.83, -2.37] | -3.41 | -2.50 | 0.89 (35.55) | 0.87 (6.21) | gain |
| item-text | 2 | 411.90 | 397.08 | -3.54 [-5.36, -1.48] | -4.21 | -3.26 | 1.32 (5.78) | 1.38 (5.18) | gain |
| slice-null | 1 | 249.89 | 12347.49 | +4830.02 [+4788.86, +4885.50] | +4825.16 | +4841.84 | 1.68 (27.41) | 1.17 (3.16) | loss |
| slice-null | 2 | 246.88 | 12256.07 | +4842.56 [+4800.63, +4882.42] | +4866.86 | +4835.71 | 0.96 (62.43) | 0.68 (3.37) | loss |
| slice-text | 1 | 6479.57 | 21931.82 | +237.43 [+234.33, +239.15] | +237.27 | +238.43 | 1.29 (27.14) | 2.23 (3.70) | loss |
| slice-text | 2 | 6428.93 | 21703.24 | +237.12 [+234.28, +239.58] | +239.04 | +235.15 | 1.05 (5.23) | 0.72 (1.91) | loss |
| vector-null | 1 | 2833.75 | 525.40 | -81.53 [-82.00, -81.23] | -81.54 | -81.71 | 1.78 (29.72) | 2.24 (8.50) | gain |
| vector-null | 2 | 2801.46 | 514.77 | -81.70 [-81.89, -81.51] | -81.69 | -81.79 | 0.65 (3.99) | 1.94 (5.00) | gain |
| vector-text | 1 | 7323.49 | 1829.51 | -75.12 [-75.29, -74.67] | -75.01 | -75.08 | 1.08 (27.86) | 1.88 (7.57) | gain |
| vector-text | 2 | 7260.82 | 1817.50 | -75.05 [-75.29, -74.58] | -74.86 | -75.10 | 1.15 (4.08) | 0.96 (4.32) | gain |
| batch-null | 1 | 4323.53 | 682.55 | -84.29 [-84.39, -84.13] | -84.35 | -84.24 | 1.14 (27.77) | 1.86 (3.35) | gain |
| batch-null | 2 | 4302.58 | 674.66 | -84.28 [-84.38, -84.13] | -84.26 | -84.30 | 0.81 (4.18) | 0.83 (3.08) | gain |
| batch-text | 1 | 8495.76 | 1429.75 | -83.24 [-83.37, -82.95] | -83.19 | -83.09 | 1.23 (37.93) | 1.47 (5.23) | gain |
| batch-text | 2 | 8363.08 | 1413.27 | -83.14 [-83.28, -83.09] | -83.18 | -83.09 | 1.44 (5.63) | 1.19 (3.17) | gain |

### Limits and sensitivity

The ten warmup passes left a visible first-batch effect. Across JVMs,
the median ratio of the first batch to its own nine-batch median was
4.24× (A) and 4.36× (B) for get-null and 27.93× and 31.14× for
take-text. The measurements do not identify the cause. The table keeps
all nine samples. As a post-hoc check, `summarize.py --late` uses only
batches 3–9 for all cases. All twelve decisions hold. For example,
take-text changed by +5.37% and +5.58% in that check.

Median same-build variation was 0.65–2.45%, with individual repeats up
to 62.43%. Rounds can share host load or frequency shifts. Both series
use the same binaries and mix of operations. The sign intervals depend
on the assumptions below and do not predict individual launches, tail
latency, other machines or other label lengths.

## Protocol fixed before timing

Compare A (0.5.1, `5e149f869710dfb71162c5af854c20e3ccb44cef`) and B
(develop including #1102, `d3c244420de6af454639a20e293b825f29917dec`).
Use fresh git archives and release builds of perftest-kotlin. Append
[retained handlers](callbacks.rs) and their public declarations only to
B's benchmark copy of the labelled fixture. Run [the common caller](Bench.kt)
separately under checked JNI on both builds before collecting any times.

* Use one host, pin each JVM to CPU 4, Temurin 17, 256 MiB fixed heap,
  G1, two active processors and synchronous compilation (`-Xbatch`).
  Leave checked JNI off for timing. No concurrent benchmark launches.
* Run two complete series of 16 rounds, repeating **every** case even if
  the first series looks clear. Alternate ABBA and BAAB by round, starting
  ABBA in series one and BAAB in series two. Reuse identical library and
  jar bytes for each build. No outlier removal or early stopping.
* Each fresh JVM does ten warmup passes then nine measured passes.
  Alternate null-first and text-first passes, starting null-first.
  For each label, time take, get, retained item callback (16,000 calls
  each), then slice put, vector get, retained batch callback (1,000
  calls each, 16 rows per call). Prepare inputs and handlers once.
  Seed each size and check put results outside timing. Accumulate id
  or list size for reads and callbacks, as in the original caller.
* For each operation and label separately, use median ns per complete
  call in each JVM. Follow the [balanced comparison](../bench-callbacks/balanced.md).
  Pair adjacent launches, take log(B/A) in each pair and average both
  logs in a round. Report the series median round score and sorted
  ranks 4 and 13 as a sign interval, transforming logs with
  `100 * (exp(x) - 1)`. Assuming independent rounds with a common
  continuous median, coverage is 97.87% per series, at least 95% for
  both series of one case together. No simultaneous claim across cases.
* Call a loss only if both intervals lie above zero and both launch
  orders' median changes are positive in both series. Apply the mirror
  rule for a gain. Otherwise leave the direction unresolved after
  the repeat. Show same-build absolute percentage changes within rounds
  as noise diagnostics. No equivalence threshold or release verdict.

## Reproduction

From the repository root with both commits available, Linux x86-64,
GNU tar and sed, taskset, cached Cargo dependencies, JDK and kotlinc on
PATH (or set `KOTLINC`). Use a fresh output directory with CPU 4 available.
Use default Cargo profiles without overrides, Rust and Cargo 1.93.0,
Temurin 17.0.21.1+2 and Kotlin 2.1.0. The host was a Ryzen 7 5800H
under WSL2, Linux 6.18.58.1, with 16 logical CPUs. Python was 3.14.9.

```sh
bench=examples/bench-jni-storage
out=target/storage
export JAVA_OPTS="-Xms128m -Xmx1g"
bash "$bench/build.sh" "$out"
bash "$bench/compile.sh" "$out"
python3 "$bench/measure.py" "$out"
python3 "$bench/summarize.py" "$out/results.csv"
python3 "$bench/summarize.py" --pairs "$out/results.csv"
```

Omit the CSV argument to check and summarize the committed data.
[build.sh](build.sh) builds the two archives separately with
`CARGO_INCREMENTAL=0`. The measured builds used
`cargo build --offline --release -p perftest-kotlin`. The script adds
`--locked` with the exact dependency resolutions saved from those builds.
[compile.sh](compile.sh) compiles the generated Kotlin, each project's
identical NativeLibrary loader and the same benchmark with Kotlin's
`-include-runtime`. [measure.py](measure.py) checks artifact hashes
before each round and at the end. Every launch uses

```sh
taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 \
  -Xbatch -Djava.library.path=target/release -jar bench.jar time
```

inside A or B. For correctness the script inserts `-Xcheck:jni` before
the library path and replaces `time` with `check`. Both printed only
`OK` with no diagnostics. Each checks initial absence, single and
16-row input reuse, repeated first and vector reads, ordered mixed
labels (null, empty, accented and repeated text), then clear to two
absent getters. Callbacks collect values so the caller can check every
field and count after returning from JNI. The item handler receives one
call per row, including zero on clear. The batch handler receives exactly
one list even on clear. Nested `use` blocks close both handlers and the
storage and check each closed flag. This checks visible lifecycle state,
without measuring native leaks.

### Measured artifacts

SHA-256 of the bytes used for both series. Independent builds can differ
in paths or other build metadata.

| Build | File | SHA-256 |
| --- | --- | --- |
| A | bench.jar | `fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` |
| A | libperftest_kotlin.so | `4aed688e713be7c8141882a176f0673c7e2df2eeb56827a5df4fc9037e76845a` |
| B | bench.jar | `3878f011a54c77839c3559089076fd86bb399ab97e25c37df84f39e0193b7cce` |
| B | libperftest_kotlin.so | `75a258e17b0d305043fb71c4e4a5a679907e2a15920d6d36bf1af49b1d7caff1` |

## What crosses the boundary

The [0.5.1 caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Bench.kt#L136-L172)
uses `Payload(42L, 7, 3.5, true, label)` or rows indexed 0 through
15 with the same label, either null or `"hello, payload"`. We use those
values and public calls with one live storage handle and two retained
handlers per JVM. Both sides pass an explicit throwing error handler.
Only imports, the payload alias and the closed-state accessor differ in
the caller. Each measured loop inlines its body and runs a fixed count.
The clock excludes setup, put verification, output and cleanup.

[A's Rust storage](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-flat/src/lib.rs#L58-L286)
wraps a vector and marks the record `repr(C)`.
[B's labelled fixture](https://github.com/milyin/prebindgen/blob/d3c244420de6af454639a20e293b825f29917dec/examples/perftest-flat/src/labelled_storage.rs)
uses a vector alias and Rust's default record layout. Both own
`Option<Box<String>>` in the same five logical fields. Neither JNI
caller passes the struct memory directly. Take moves into a fresh
one-element vector, slice put clones the reconstructed borrow with
`to_vec()`, and each replacement drops the previous vector. Get clones
the first row, vector get clones the nonempty batch. The retained
closures borrow each row or the whole slice once per delivery in the
timed cases. B's shipped labelled package at this revision lacks the
two callbacks. The build adds them with the same boxed `Fn` bodies
as A, leaving the storage operations and both generators unchanged.

Inspect A under `examples/perftest-kotlin` in its archive after the
build, in `src/generated_bindings.rs` and
`kotlin/generated/io/prebindgen/perftest{.kt,/storage.kt}`.
For B use `target/release/build/perftest-kotlin-*/out/bindings.rs`
and `kotlin/io/prebindgen/perftest/labelled/Functions.kt` under that
same output directory. Both use the generated public wrappers, including
handle locks, conversion, error handling and callback trampolines.

| Case and public call | A | B |
| --- | --- | --- |
| take · storagePutByTake | Five scalar/string arguments after the handle, nullable string decoded into a box when present | Same shape and ownership, generated record reconstruction |
| get · storageGet | A Kotlin builder receives fields, generated Rust clones the label again | Return capture receives presence and fields, generated Rust moves the owned label |
| item · storageCallback | Raw callback adapter reconstructs one record, Rust clones the borrowed label | Adapter reconstructs one record, Rust reads the label by reference |
| slice · storagePutSlice | Kotlin allocates a native temporary vector, pushes each row through JNI, calls storage and frees the temporary | Kotlin snapshots the list into object arrays with boxed scalars. Rust [checks and unboxes fields](../../prebindgen-jni-runtime/src/sequence.rs) through JNI inside per-row local frames to build a temporary vector |
| vector · storageGetVec | Kotlin list filled by per-row folder calls, generated label clones | Bulk byte array decoded to a Kotlin list |
| batch · storageCallbackVec | Per-row folder calls with cloned labels, then one user callback | Borrowed rows encoded into a byte array, decoded to one list for one user callback |

These differences are part of the end-to-end comparison. There is no
isolated measurement of the cost of any one conversion or layout choice.

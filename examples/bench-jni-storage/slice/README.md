# Borrowed JNI storage input with optional boxed labels

> These results cover the first packed implementation. See the
> [follow-up measurements](recovery/README.md) for the revised slice
> buffers and the repeat of all controls.

**Slice replacement was about 6% slower with null labels and 55% faster
with text.** These are 16-row `storagePutSlice` calls against 0.5.1 on
one host. Kotlin still takes a list snapshot and Rust still clones
the borrowed slice into storage.

| Label | Series | 0.5.1 ns | Candidate ns | Paired time change vs 0.5.1 |
| --- | ---: | ---: | ---: | ---: |
| null | 1 | 239.54 | 251.99 | +5.78% [+4.53, +7.22] |
| null | 2 | 239.50 | 251.17 | +6.09% [+3.96, +7.05] |
| hello, payload | 1 | 6230.54 | 2770.88 | −55.46% [−55.90, −55.19] |
| hello, payload | 2 | 6228.31 | 2765.62 | −55.36% [−55.87, −55.14] |

- **Reproduction.** Before the change, unchanged develop took about 49×
  baseline without text (+4810% and +4785%) and 3.3× with text (+232%
  and +237%). Both series retained all 12 cases.
- **Transport.** Changing only the automatic selection rule brought the
  null median down from 11.8 µs to 284–287 ns and text from 20.7–20.8 µs
  to 2.76 µs. Paired time fell by about 97.6% and 86.7%, respectively.
- **Native checks.** Against that packed build, the two inlining changes
  saved another 11.05% and 10.50% without text. The text direction was
  unresolved. A separate null single-get control got 2.36% and 2.15%
  slower in this comparison.
- **Residual.** The null gap against 0.5.1 exceeds median repeat variation
  and both intervals exclude zero. Using only batches 3–9 still gives
  +5.92% and +5.73% for null and −55.44% and −55.37% with text. The data
  do not isolate the remaining ~12 ns among snapshot, packing, transfer,
  reconstruction and storage work. An owned echo omits the storage clone
  and cannot resolve this gap.

## Other operations

The direct develop-to-candidate run measured −97.86% in both series for
slice-null and −86.67% and −86.53% for slice-text. **Five controls lost
ground against unchanged develop.** Each still beat 0.5.1 in the matched
baseline run. No control crossed from a gain to a loss against
0.5.1.

| Control | Candidate vs develop, series 1 / 2 | Candidate vs 0.5.1, series 1 / 2 |
| --- | ---: | ---: |
| get-null | +1.89% / +2.15% | −2.90% / −2.05% |
| item-text | +2.34% / +1.82% | −5.60% / −5.41% |
| vector-null | +2.53% / +2.04% | −81.85% / −81.66% |
| vector-text | +4.13% / +5.05% | −73.40% / −73.42% |
| batch-text | +5.62% / +6.14% | −81.90% / −81.69% |

Four shifts were visible with packing alone. The get-null loss appeared
in the native comparison. Only the slice entry changed in the generated
bindings. These are measurements in a mixed caller and do not establish
a direct slowdown in each control's conversion. The run did not separate
code placement, allocation pressure or JVM compilation effects.

The earlier take-null (+7.14%, +7.36%), take-text (+3.14%, +3.28%)
and item-null (+12.53%, +12.55%) losses against 0.5.1 remain.
Item-null improved against develop. Both takes, get-text and batch-null
were unresolved against develop. Get-text and batch-null beat 0.5.1.
No release-wide parity claim follows from these runs.

## What changed

The previous automatic JNI input rule looked through one optional field and
required a direct scalar or text value. It stopped at the resolved Rust box.
That explains why the [owned control](../../bench-callbacks/flat.rs) with
`Option<String>` used a frame while the slice with `Option<Box<String>>`
still used object rows. The difference in the fields matters. Borrowing
alone did not exclude a list from automatic packing.

The [resolver](../../../prebindgen-jni/src/declarations/resolution.rs)
now looks through one matching `SourceBox` as well. The original conversion
tree still constructs the box. Type and parameter overrides, conversions,
handles, compound fields and the JVM slot guard retain their previous
rules. Regenerate both sides together. For these newly packed lists
the frame must fit in one JVM byte array and malformed UTF-16 goes to
the input error handler. See the [transport rules](../../../README.md#bulk-c-representation-expansions).

The [generated Kotlin](../../perftest-kotlin/generated/kotlin/io/prebindgen/perftest/labelled/Functions.kt)
takes one list snapshot. It writes fixed fields including presence flags and
only revisits that snapshot to append present UTF-8 data. The
[generated Rust](../../perftest-kotlin/generated/bindings.rs) copies the
frame, validates the row range and reconstructs owned rows. This removes
the per-row object arrays, scalar boxing, JNI local frames and field reads.
The [storage implementation](../../perftest-flat/src/labelled_storage.rs)
still borrows the temporary slice, clones with `to_vec()` and drops the
old vector. The storage lock, error handler, callbacks and public caller
are unchanged. The transport comparison measures these conversion changes
together. It cannot isolate the cost of each allocation or JNI call.

The second change affects [JNI bulk readers](../../../prebindgen-jni-runtime/src/bulk.rs).
The packed build's release disassembly showed an out-of-line call to
`Reader::rows` with the constant 48-byte stride and in-loop bounds checks
for variable data. Inlining the former makes the stride visible during
optimization. Keeping `buffer_range` out of line shrinks the loop body
for absent data. All checks still run for selected values. The comparison
between the two packed builds measures both compiler hints together.
Their generated Rust, Kotlin and benchmark jars match byte for byte.

## Reproduction

Run from the root with a fresh destination, the cached dependencies,
CPU 4 available and the [original tools and protocol](../README.md#protocol-fixed-before-timing).
This run used Linux 6.18.58.1 under WSL2, Ryzen 7 5800H, Rust and Cargo
1.93.0, Kotlin 2.1.0, Temurin 17.0.21.1+2 and Python 3.14.9.

```sh
bash examples/bench-jni-storage/slice/reproduce.sh target/storage-slice
```

[The script](reproduce.sh) archives each revision, uses the saved A or B
lock with `cargo build --locked --offline --release -p perftest-kotlin`
and uses [compile.sh](../compile.sh) with the same [Bench.kt](../Bench.kt).
All develop-based builds use their shipped handlers. No callback patch
is needed. The unchanged comparison ran before the generator edit.
The remaining comparisons ran consecutively after builds and tests.
No builds or other benchmarks were launched alongside the timed JVMs.
Each comparison passed the separate checked JNI verification on both sides.
[measure.py](../measure.py) verified artifact identity throughout.

| Build | Git revision |
| --- | --- |
| 0.5.1 | `5e149f869710dfb71162c5af854c20e3ccb44cef` |
| develop | `2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0` |
| packed | `b72526bddd48a42ec24c441813d4092d43f01814` |
| candidate | `07607d5890a80a3926f586fdf971b3c2ea6db258` |

SHA-256 of timed artifacts follows.

| Build | bench.jar | libperftest_kotlin.so |
| --- | --- | --- |
| 0.5.1 | `fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` | `4aed688e713be7c8141882a176f0673c7e2df2eeb56827a5df4fc9037e76845a` |
| develop | `382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc` | `c76e27315af76c594d80e6812583d5968bc7531a42e6db78c1ee8569bcecb2bd` |
| packed | `48a173f111bb76878df15fee0ad28da910d48ec63da5deddfa65e7fe750562d9` | `e8dabf16993499c3dc3b0a75ac571f203003679d2b650163f8e4bfc70fa2082f` |
| candidate | `48a173f111bb76878df15fee0ad28da910d48ec63da5deddfa65e7fe750562d9` | `fd39a8c4da38f72228369438626eb64db530662d02ba3424cdc319057ff2ad0b` |

## Checks and owned controls

The workspace tests passed with 828 tests. The one ignored compiler test
ran in the boundary suite. The 519 generated files matched. The
[storage smoke client](../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
checks 5,000 rows, one read per list element, order and field equality,
absent, empty, accented, supplementary and embedded NUL text, malformed
UTF-16 on a late row, one failure callback, unchanged storage, reuse
and clear. The [generator test](../../../prebindgen-jni/src/tests.rs)
checks both boxed scalar and optional boxed text, owned and borrowed
inputs, a local override, a canonical conversion and ordinary local-frame
release. The boundary suite also exercises ordinary and bulk inputs up
to 4,096 rows and failure recovery under checked JNI.

```sh
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
cargo fmt --all -- --check
cargo test --workspace --offline
cargo clippy --offline -p prebindgen-jni -p prebindgen-jni-runtime --all-targets -- -D warnings
cargo build --offline --workspace
python3 examples/record-generated.py --check
SANITIZE=1 python3 examples/check.py
```

The [owned caller](../../bench-callbacks/CallbackBench.kt) passed its
separate checked JVM on all three revisions. [CheckInput.kt](../../bench-callbacks/CheckInput.kt)
printed `INPUT OK` on the candidate. To rerun these controls from a clean
checkout, set `main`, `develop` and `candidate` to clean checkouts of the
three corresponding revisions above. Use the same JDK and Kotlin on PATH.

```bash
cb=examples/bench-callbacks
variants=()
for name in main develop candidate; do
    d=target/owned-$name
    python3 -B "$cb/run.py" --checkout "${!name}" --output "$d" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
    variants+=(--variant "$name=$d")
done
kotlinc -cp "$d/bench.jar" "$cb/CheckInput.kt" -d "$d/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
    -cp "$d/bench.jar:$d/check-input.jar" CheckInputKt
for suite in directions calls; do
    taskset -c 4,6,8,10 python3 -B "$cb/compare.py" "${variants[@]}" \
        --jvms 6 --iterations 80000 "--$suite" --output "target/$suite"
done
```

Six fresh JVMs per build per suite gave these medians of JVM medians
in ns per 16-row call. [Directional results](directions.json) and
[echo results](calls.json) include artifact identities, ranges and all
batches. These rotating smoke comparisons have different labels, payload
ownership and work from the storage benchmark. All six candidate medians
were below 0.5.1. Small differences from develop remain inconclusive
with this shorter design.

| Case | 0.5.1 | develop | candidate |
| --- | ---: | ---: | ---: |
| Input null | 232.79 | 224.44 | 216.85 |
| Input text | 5257.27 | 1758.59 | 1765.48 |
| Output null | 2796.03 | 545.21 | 548.80 |
| Output text | 6555.77 | 1740.34 | 1745.07 |
| Echo null | 2545.70 | 779.83 | 753.28 |
| Echo text | 10872.20 | 3346.80 | 3364.65 |

## Storage comparisons

Each table gives two series of 16 alternating ABBA/BAAB rounds, 128 fresh
JVMs total per table. In every series the A and B columns are medians of
32 JVM medians in ns per complete call. Positive changes mean B took
longer. The estimate combines adjacent log ratios within each round and
reports the median across rounds. Brackets give ranks 4 and 13 transformed
back to percent. AB and BA split by order. Repeat columns are median
(maximum) absolute percentage change within a round for the same build.

The [fixed decision rule](../README.md#protocol-fixed-before-timing)
requires both intervals and both orders in both series to agree on a
direction. Unresolved results do not demonstrate equality. Coverage
assumes independent rounds with a continuous common median and applies
per case, without simultaneous coverage across cases or tables. The same
artifacts recur across comparisons. CPU frequency, shared host noise,
code layout, JVM warmup and the mix of operations can affect results.
All launches and all nine batches per case are retained.

Run `python3 -B examples/bench-jni-storage/summarize.py --pairs FILE`
with any linked CSV for the individual pairs and round scores.
Omit `--pairs` for the table or use `--late` for the sensitivity check.

### A = 0.5.1, B = develop

[Raw samples](original.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.75 | 29.78 | +6.85 [+6.33, +8.41] | +7.14 | +6.97 | 1.21 (9.52) | 1.16 (55.10) | loss |
| take-null | 2 | 27.73 | 29.87 | +7.90 [+7.13, +9.28] | +7.98 | +7.64 | 0.91 (4.05) | 1.29 (9.21) | loss |
| take-text | 1 | 353.03 | 364.62 | +2.79 [+2.12, +4.52] | +3.28 | +2.37 | 1.50 (6.98) | 0.56 (40.81) | loss |
| take-text | 2 | 352.91 | 363.37 | +2.89 [+1.04, +4.43] | +2.11 | +4.06 | 1.05 (4.34) | 1.26 (5.31) | loss |
| get-null | 1 | 161.47 | 153.39 | -4.83 [-5.74, -4.37] | -5.23 | -4.81 | 1.11 (3.69) | 1.65 (85.38) | gain |
| get-null | 2 | 160.70 | 152.74 | -4.76 [-5.35, -4.06] | -5.32 | -4.68 | 1.28 (8.44) | 1.48 (10.35) | gain |
| get-text | 1 | 400.55 | 353.77 | -11.44 [-12.37, -10.18] | -11.57 | -10.84 | 1.24 (3.30) | 1.88 (4.65) | gain |
| get-text | 2 | 400.55 | 361.11 | -9.80 [-11.02, -8.57] | -11.11 | -9.90 | 1.49 (6.46) | 1.53 (8.10) | gain |
| item-null | 1 | 147.52 | 176.50 | +19.29 [+18.34, +21.43] | +19.79 | +19.44 | 1.73 (5.98) | 1.35 (6.12) | loss |
| item-null | 2 | 146.19 | 174.80 | +19.85 [+18.27, +20.67] | +18.69 | +19.26 | 1.08 (4.24) | 1.24 (4.46) | loss |
| item-text | 1 | 395.49 | 366.67 | -7.13 [-8.16, -5.83] | -7.47 | -7.18 | 1.62 (4.49) | 0.81 (3.81) | gain |
| item-text | 2 | 394.54 | 368.53 | -6.28 [-7.15, -5.52] | -6.30 | -6.05 | 1.14 (6.14) | 1.28 (5.77) | gain |
| slice-null | 1 | 239.27 | 11799.77 | +4810.23 [+4742.24, +4858.43] | +4822.11 | +4819.11 | 0.78 (4.32) | 0.69 (3.63) | loss |
| slice-null | 2 | 239.62 | 11740.68 | +4784.76 [+4727.03, +4854.04] | +4805.89 | +4788.32 | 0.96 (61.21) | 1.56 (6.54) | loss |
| slice-text | 1 | 6215.04 | 20746.39 | +232.43 [+231.43, +233.44] | +232.88 | +231.15 | 0.99 (4.67) | 0.96 (4.01) | loss |
| slice-text | 2 | 6196.34 | 20867.49 | +237.02 [+233.13, +240.56] | +238.05 | +238.34 | 0.88 (2.66) | 1.39 (5.39) | loss |
| vector-null | 1 | 2729.69 | 485.38 | -82.21 [-82.39, -81.94] | -82.31 | -82.15 | 0.51 (2.59) | 1.43 (6.78) | gain |
| vector-null | 2 | 2729.88 | 485.65 | -82.21 [-82.45, -81.93] | -82.35 | -82.11 | 0.75 (4.80) | 1.29 (4.21) | gain |
| vector-text | 1 | 7022.14 | 1746.53 | -75.05 [-75.29, -74.87] | -74.84 | -75.24 | 1.44 (3.29) | 1.28 (4.43) | gain |
| vector-text | 2 | 7010.07 | 1752.40 | -75.01 [-75.32, -74.65] | -75.00 | -75.08 | 1.70 (5.05) | 1.10 (4.01) | gain |
| batch-null | 1 | 4186.12 | 650.73 | -84.41 [-84.61, -84.26] | -84.43 | -84.37 | 0.53 (2.58) | 0.96 (2.53) | gain |
| batch-null | 2 | 4183.46 | 650.84 | -84.39 [-84.63, -84.31] | -84.50 | -84.33 | 0.98 (2.87) | 1.29 (4.72) | gain |
| batch-text | 1 | 8090.62 | 1361.08 | -83.14 [-83.29, -82.96] | -83.12 | -83.23 | 1.22 (3.75) | 1.13 (5.34) | gain |
| batch-text | 2 | 8055.18 | 1366.80 | -83.11 [-83.28, -82.88] | -83.08 | -83.09 | 1.12 (5.47) | 1.31 (3.89) | gain |

### A = 0.5.1, B = candidate

[Raw samples](candidate.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.65 | 29.79 | +7.14 [+5.93, +8.52] | +6.66 | +7.42 | 0.78 (22.28) | 1.25 (3.62) | loss |
| take-null | 2 | 27.78 | 29.74 | +7.36 [+5.09, +7.96] | +7.24 | +7.43 | 1.03 (15.21) | 1.16 (3.63) | loss |
| take-text | 1 | 351.68 | 364.01 | +3.14 [+2.39, +5.14] | +3.10 | +3.24 | 1.68 (5.49) | 0.96 (4.74) | loss |
| take-text | 2 | 353.14 | 364.59 | +3.28 [+2.64, +3.88] | +3.02 | +3.63 | 0.83 (3.86) | 1.52 (23.07) | loss |
| get-null | 1 | 161.15 | 156.33 | -2.90 [-3.49, -2.33] | -2.86 | -3.08 | 0.70 (4.36) | 1.15 (4.41) | gain |
| get-null | 2 | 160.65 | 156.25 | -2.05 [-2.80, -0.55] | -1.88 | -2.10 | 1.30 (4.03) | 0.86 (10.08) | gain |
| get-text | 1 | 405.66 | 360.66 | -10.70 [-11.64, -9.94] | -10.87 | -11.15 | 1.77 (5.34) | 1.51 (4.38) | gain |
| get-text | 2 | 401.78 | 360.17 | -10.49 [-11.52, -9.43] | -9.82 | -11.00 | 2.08 (5.73) | 1.00 (13.86) | gain |
| item-null | 1 | 147.21 | 166.54 | +12.53 [+11.62, +13.93] | +13.04 | +12.59 | 1.54 (14.65) | 1.71 (11.87) | loss |
| item-null | 2 | 149.04 | 168.28 | +12.55 [+10.32, +13.43] | +12.17 | +12.59 | 1.58 (12.24) | 2.14 (5.54) | loss |
| item-text | 1 | 398.50 | 377.09 | -5.60 [-6.67, -4.57] | -5.31 | -5.63 | 1.42 (6.77) | 1.44 (6.92) | gain |
| item-text | 2 | 397.25 | 377.12 | -5.41 [-6.59, -3.94] | -5.27 | -5.68 | 1.63 (5.47) | 1.17 (12.34) | gain |
| slice-null | 1 | 239.54 | 251.99 | +5.78 [+4.53, +7.22] | +5.64 | +5.28 | 0.52 (3.98) | 3.00 (6.20) | loss |
| slice-null | 2 | 239.50 | 251.17 | +6.09 [+3.96, +7.05] | +4.37 | +6.96 | 0.41 (60.03) | 2.69 (29.02) | loss |
| slice-text | 1 | 6230.54 | 2770.88 | -55.46 [-55.90, -55.19] | -55.46 | -55.34 | 1.24 (4.43) | 1.36 (2.30) | gain |
| slice-text | 2 | 6228.31 | 2765.62 | -55.36 [-55.87, -55.14] | -55.63 | -55.55 | 0.99 (2.42) | 0.79 (9.98) | gain |
| vector-null | 1 | 2713.87 | 494.48 | -81.85 [-82.16, -81.65] | -81.90 | -81.71 | 0.81 (7.95) | 1.96 (7.19) | gain |
| vector-null | 2 | 2708.63 | 495.87 | -81.66 [-81.83, -81.39] | -81.62 | -81.61 | 1.25 (9.58) | 1.51 (8.55) | gain |
| vector-text | 1 | 6922.08 | 1839.80 | -73.40 [-73.66, -73.10] | -73.33 | -73.36 | 1.77 (4.28) | 1.15 (5.41) | gain |
| vector-text | 2 | 6869.23 | 1825.05 | -73.42 [-73.83, -72.97] | -73.37 | -73.45 | 0.84 (4.96) | 1.27 (11.94) | gain |
| batch-null | 1 | 4107.32 | 649.02 | -84.18 [-84.48, -84.00] | -84.37 | -84.14 | 1.19 (4.89) | 3.86 (14.79) | gain |
| batch-null | 2 | 4073.67 | 642.09 | -84.21 [-84.39, -83.97] | -84.16 | -84.20 | 0.69 (7.06) | 1.47 (19.11) | gain |
| batch-text | 1 | 8038.43 | 1458.74 | -81.90 [-82.05, -81.58] | -82.01 | -81.86 | 1.73 (3.73) | 1.44 (7.18) | gain |
| batch-text | 2 | 7949.27 | 1449.67 | -81.69 [-82.22, -81.39] | -81.67 | -81.78 | 0.84 (5.19) | 2.53 (15.75) | gain |

### A = develop, B = packed

[Raw samples](transport.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 29.90 | 29.91 | +0.02 [-1.54, +0.53] | -0.81 | +0.69 | 1.07 (6.11) | 1.33 (18.43) | unresolved |
| take-null | 2 | 29.76 | 29.72 | -0.03 [-0.69, +1.12] | +0.51 | -0.63 | 1.42 (5.24) | 1.30 (17.69) | unresolved |
| take-text | 1 | 366.23 | 361.78 | -0.73 [-2.40, +1.80] | -1.38 | -0.61 | 1.38 (3.32) | 4.31 (7.02) | unresolved |
| take-text | 2 | 364.71 | 358.46 | -1.44 [-2.42, -0.56] | -0.98 | -2.01 | 1.43 (6.94) | 1.92 (9.41) | unresolved |
| get-null | 1 | 154.18 | 152.51 | -0.91 [-1.60, -0.07] | -0.99 | -0.38 | 1.18 (4.30) | 1.26 (7.77) | unresolved |
| get-null | 2 | 153.19 | 151.83 | -1.13 [-1.85, +0.05] | -0.84 | -1.24 | 0.70 (3.87) | 1.22 (2.59) | unresolved |
| get-text | 1 | 359.37 | 364.11 | +0.40 [-0.33, +1.67] | +0.87 | +0.78 | 1.51 (3.91) | 2.19 (4.69) | unresolved |
| get-text | 2 | 359.37 | 359.35 | -0.38 [-1.06, +0.69] | -0.48 | -0.13 | 1.28 (5.99) | 2.07 (4.28) | unresolved |
| item-null | 1 | 175.38 | 171.56 | -2.52 [-3.23, -0.03] | -3.02 | -2.05 | 0.88 (5.96) | 1.35 (10.52) | gain |
| item-null | 2 | 175.11 | 170.71 | -2.24 [-4.21, -1.43] | -2.33 | -2.82 | 1.06 (3.60) | 1.20 (3.60) | gain |
| item-text | 1 | 368.80 | 380.22 | +3.06 [+2.01, +4.26] | +2.95 | +3.27 | 1.39 (4.48) | 1.18 (2.51) | loss |
| item-text | 2 | 368.01 | 377.87 | +2.61 [+1.61, +3.25] | +3.08 | +1.48 | 1.59 (4.07) | 1.05 (5.17) | loss |
| slice-null | 1 | 11757.75 | 286.85 | -97.56 [-97.62, -97.53] | -97.57 | -97.55 | 1.20 (3.34) | 2.80 (9.34) | gain |
| slice-null | 2 | 11770.20 | 284.07 | -97.59 [-97.61, -97.55] | -97.59 | -97.59 | 0.83 (2.19) | 1.75 (7.41) | gain |
| slice-text | 1 | 20798.68 | 2758.35 | -86.76 [-86.89, -86.65] | -86.71 | -86.73 | 1.08 (4.85) | 1.33 (3.99) | gain |
| slice-text | 2 | 20700.68 | 2756.74 | -86.70 [-86.82, -86.60] | -86.70 | -86.72 | 1.28 (3.24) | 0.95 (2.42) | gain |
| vector-null | 1 | 483.82 | 502.52 | +4.02 [+2.41, +5.41] | +3.99 | +3.94 | 1.09 (5.70) | 1.84 (6.29) | loss |
| vector-null | 2 | 482.96 | 501.56 | +3.91 [+2.86, +5.19] | +4.61 | +3.53 | 1.62 (6.63) | 1.78 (4.38) | loss |
| vector-text | 1 | 1751.34 | 1858.28 | +5.95 [+4.50, +6.90] | +5.18 | +5.97 | 1.38 (4.44) | 1.27 (8.03) | loss |
| vector-text | 2 | 1745.83 | 1841.30 | +5.23 [+4.46, +6.45] | +5.27 | +5.50 | 1.20 (7.50) | 1.34 (12.09) | loss |
| batch-null | 1 | 648.45 | 649.00 | +0.36 [-1.52, +1.06] | +0.32 | -0.08 | 1.29 (5.52) | 1.41 (8.63) | unresolved |
| batch-null | 2 | 649.05 | 645.58 | +0.38 [-1.72, +2.03] | -0.57 | +0.28 | 1.21 (6.81) | 3.01 (9.58) | unresolved |
| batch-text | 1 | 1357.91 | 1448.08 | +6.60 [+5.52, +7.63] | +6.81 | +6.96 | 1.16 (7.07) | 1.38 (8.72) | loss |
| batch-text | 2 | 1354.40 | 1444.53 | +6.53 [+5.56, +7.78] | +7.71 | +5.98 | 0.57 (4.04) | 1.39 (5.36) | loss |

### A = packed, B = candidate

[Raw samples](bounds.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 29.87 | 29.81 | +0.03 [-0.61, +1.27] | +0.24 | +0.06 | 0.86 (2.04) | 0.99 (9.97) | unresolved |
| take-null | 2 | 29.86 | 29.72 | -0.29 [-1.22, +0.10] | -0.76 | -0.53 | 0.63 (20.14) | 1.52 (14.26) | unresolved |
| take-text | 1 | 359.21 | 365.63 | +1.63 [-0.16, +3.07] | +1.97 | +1.11 | 1.59 (7.05) | 2.37 (9.22) | unresolved |
| take-text | 2 | 360.88 | 361.44 | +0.41 [-0.80, +1.60] | +0.64 | +0.69 | 1.54 (5.09) | 1.20 (3.08) | unresolved |
| get-null | 1 | 152.14 | 156.43 | +2.36 [+1.91, +4.70] | +2.51 | +3.64 | 1.36 (7.91) | 1.36 (11.11) | loss |
| get-null | 2 | 152.13 | 156.16 | +2.15 [+0.64, +3.12] | +2.30 | +2.30 | 1.72 (9.15) | 1.12 (4.62) | loss |
| get-text | 1 | 360.97 | 361.49 | +0.42 [-0.28, +1.30] | +0.04 | +0.73 | 1.75 (8.52) | 1.01 (13.30) | unresolved |
| get-text | 2 | 361.71 | 359.99 | -0.30 [-1.88, +1.46] | -0.90 | -0.02 | 1.84 (9.38) | 1.45 (4.07) | unresolved |
| item-null | 1 | 171.25 | 168.46 | -1.82 [-3.29, +0.06] | -2.08 | -0.84 | 1.84 (11.73) | 1.97 (8.59) | unresolved |
| item-null | 2 | 170.65 | 168.88 | -1.26 [-3.47, -0.65] | -1.41 | -2.07 | 1.71 (9.44) | 1.59 (5.17) | unresolved |
| item-text | 1 | 377.91 | 377.60 | -0.01 [-1.10, +1.21] | -0.15 | +0.42 | 1.22 (3.04) | 0.99 (9.12) | unresolved |
| item-text | 2 | 378.56 | 376.68 | -0.73 [-2.38, +0.38] | -1.48 | -0.51 | 1.64 (5.62) | 1.06 (6.19) | unresolved |
| slice-null | 1 | 284.18 | 254.16 | -11.05 [-11.53, -9.15] | -11.40 | -10.42 | 1.16 (9.61) | 1.91 (6.20) | gain |
| slice-null | 2 | 285.10 | 252.69 | -10.50 [-11.22, -9.41] | -10.75 | -10.77 | 1.95 (5.20) | 2.28 (8.16) | gain |
| slice-text | 1 | 2755.55 | 2774.38 | +0.46 [+0.12, +1.62] | -0.28 | +0.93 | 0.88 (2.41) | 1.46 (30.17) | unresolved |
| slice-text | 2 | 2759.01 | 2764.67 | +0.31 [-0.70, +1.05] | +0.25 | +0.38 | 1.25 (3.23) | 1.13 (2.97) | unresolved |
| vector-null | 1 | 501.24 | 493.21 | -1.43 [-3.26, +0.65] | -1.82 | -1.22 | 1.65 (3.55) | 1.56 (5.91) | unresolved |
| vector-null | 2 | 502.56 | 495.43 | -1.37 [-3.01, -0.32] | -1.77 | -1.53 | 2.51 (5.34) | 1.67 (12.39) | unresolved |
| vector-text | 1 | 1837.58 | 1835.48 | -0.63 [-1.80, +0.75] | -0.33 | +0.06 | 1.27 (6.94) | 2.09 (4.00) | unresolved |
| vector-text | 2 | 1842.93 | 1828.83 | -0.92 [-1.24, -0.18] | -1.13 | -0.38 | 1.16 (5.92) | 1.66 (7.00) | unresolved |
| batch-null | 1 | 649.30 | 649.23 | -0.98 [-1.73, +2.15] | -0.32 | -1.23 | 2.65 (11.41) | 3.12 (11.43) | unresolved |
| batch-null | 2 | 648.24 | 645.24 | -0.15 [-2.73, +1.17] | +0.01 | -0.36 | 0.98 (7.72) | 2.69 (18.49) | unresolved |
| batch-text | 1 | 1441.92 | 1438.16 | -0.25 [-1.27, +1.34] | -0.83 | +0.85 | 1.15 (8.71) | 1.57 (5.71) | unresolved |
| batch-text | 2 | 1445.05 | 1443.59 | -0.65 [-1.75, +0.94] | -0.17 | -0.20 | 1.58 (4.92) | 2.04 (9.17) | unresolved |

### A = develop, B = candidate

[Raw samples](integrated.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 29.88 | 29.75 | -0.96 [-1.75, +0.21] | -0.54 | -0.90 | 0.88 (26.40) | 1.53 (2.96) | unresolved |
| take-null | 2 | 29.99 | 29.89 | +0.13 [-1.00, +0.65] | +0.34 | -1.29 | 1.77 (11.25) | 1.00 (20.23) | unresolved |
| take-text | 1 | 365.70 | 362.93 | -0.65 [-1.06, +0.29] | -0.76 | -0.39 | 0.73 (2.89) | 0.87 (5.76) | unresolved |
| take-text | 2 | 364.91 | 363.60 | -0.61 [-1.67, +0.68] | -0.90 | -0.34 | 1.55 (3.24) | 0.85 (4.17) | unresolved |
| get-null | 1 | 153.77 | 156.34 | +1.89 [+0.77, +2.45] | +1.67 | +1.62 | 1.22 (4.48) | 1.13 (4.26) | loss |
| get-null | 2 | 153.20 | 156.90 | +2.15 [+1.43, +3.09] | +1.73 | +2.81 | 0.82 (3.49) | 1.49 (4.34) | loss |
| get-text | 1 | 361.44 | 359.07 | -0.31 [-1.03, +0.41] | +0.36 | -0.25 | 1.92 (5.98) | 0.96 (2.58) | unresolved |
| get-text | 2 | 357.60 | 361.70 | +1.12 [-0.31, +1.95] | +1.05 | +0.87 | 2.58 (5.03) | 1.57 (5.31) | unresolved |
| item-null | 1 | 175.77 | 168.12 | -4.31 [-4.90, -2.34] | -3.37 | -4.61 | 1.07 (3.28) | 1.07 (6.47) | gain |
| item-null | 2 | 174.66 | 169.01 | -3.08 [-5.20, -1.74] | -3.39 | -3.35 | 1.46 (3.72) | 1.80 (6.47) | gain |
| item-text | 1 | 369.22 | 376.96 | +2.34 [+1.25, +3.02] | +2.25 | +1.64 | 1.44 (4.76) | 0.90 (4.63) | loss |
| item-text | 2 | 368.23 | 378.04 | +1.82 [+1.13, +4.15] | +2.12 | +1.76 | 1.62 (4.60) | 1.86 (4.88) | loss |
| slice-null | 1 | 11756.00 | 250.90 | -97.86 [-97.89, -97.83] | -97.86 | -97.87 | 1.43 (2.62) | 1.52 (12.01) | gain |
| slice-null | 2 | 11764.99 | 251.91 | -97.86 [-97.89, -97.80] | -97.86 | -97.87 | 0.84 (4.01) | 1.39 (10.33) | gain |
| slice-text | 1 | 20782.84 | 2771.41 | -86.67 [-86.75, -86.58] | -86.71 | -86.69 | 0.68 (3.20) | 0.93 (4.38) | gain |
| slice-text | 2 | 20667.95 | 2783.06 | -86.53 [-86.68, -86.42] | -86.53 | -86.56 | 0.88 (4.35) | 0.77 (5.03) | gain |
| vector-null | 1 | 483.25 | 490.40 | +2.53 [+0.56, +3.77] | +2.89 | +1.61 | 1.23 (3.85) | 3.09 (4.54) | loss |
| vector-null | 2 | 483.58 | 495.44 | +2.04 [+1.02, +2.93] | +3.45 | +1.01 | 1.61 (3.74) | 1.57 (5.45) | loss |
| vector-text | 1 | 1746.77 | 1823.59 | +4.13 [+2.51, +6.20] | +4.58 | +4.01 | 0.92 (4.62) | 1.22 (4.14) | loss |
| vector-text | 2 | 1749.20 | 1834.01 | +5.05 [+4.03, +5.82] | +4.96 | +4.61 | 1.11 (7.11) | 1.10 (4.46) | loss |
| batch-null | 1 | 648.16 | 641.95 | -0.96 [-1.93, +0.53] | -1.17 | -0.84 | 1.34 (3.99) | 2.24 (3.63) | unresolved |
| batch-null | 2 | 646.28 | 646.49 | +0.04 [-0.90, +1.63] | +0.13 | -0.21 | 1.93 (3.87) | 1.65 (5.42) | unresolved |
| batch-text | 1 | 1360.83 | 1437.09 | +5.62 [+4.91, +6.79] | +6.12 | +5.81 | 1.08 (2.78) | 1.20 (2.98) | loss |
| batch-text | 2 | 1361.92 | 1440.39 | +6.14 [+4.87, +7.71] | +5.22 | +6.49 | 0.71 (3.49) | 1.73 (4.89) | loss |

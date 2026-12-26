# Retained callbacks with optional string arguments

[Task 1118](https://github.com/milyin/prebindgen/issues/1118) covers the time
from Kotlin entry to return for one stored row and one retained handler.
Registration, seeding, checks and closing stay outside the timer.

See the [second host after the Kotlin naming merge](repeat/README.md)
for the current comparison, including the unresolved null result in the
three-way run and the gains in a separate baseline repeat.

**The final guard recovered null delivery against 0.5.1.** On this host
unchanged develop took about 177 ns per null item. With the guard the
call took about 140 ns. Both label cases now beat 0.5.1. The full
[paired results](tables.md) include all controls, launch orders and
same-build noise. Negative changes mean less time.

| Comparison | Null item, series 1 / 2 | Text item, series 1 / 2 |
| --- | ---: | ---: |
| [Develop vs 0.5.1](original.csv) | +19.95% / +20.23% | −6.66% / −6.99% |
| [Deferred frame vs 0.5.1](deferred.csv) | −4.91% / −4.96% | −4.30% / −3.83% |
| [Deferred frame vs develop](deferred-direct.csv) | −21.15% / −21.49% | +2.67% / +2.79% |
| [Guarded string vs 0.5.1](guarded.csv) | −6.21% / −5.69% | −10.93% / −10.68% |
| [Guarded string vs develop](guarded-direct.csv) | −20.52% / −20.82% | −3.55% / −3.85% |

Against 0.5.1 the guarded build kept the batch gains of 83–85%, vector
gains of 74–83% and single-get gains of 3–7%. Four pre-existing losses
remain. [Single take](https://github.com/milyin/prebindgen/issues/1119)
took 8% longer without a label and 4–5% longer with text.
[Slice replacement](https://github.com/milyin/prebindgen/issues/1117)
took about 48 times as long without labels and 3.3 times as long with
text. This base excludes the separate slice change.

**One control lost ground against develop.** Single get with text
cost 5.88% and 6.18% more, though still 6.68% and 5.90% faster than
0.5.1. See the [wrapper check](#text-get-control). Null slice replacement
improved by 1.57% and 1.28% against develop. The other eight controls
were unresolved in this comparison, including both batch cases.

Using only batches 3–9 kept every classification against 0.5.1. Against
develop, null vector get changed from unresolved to a loss on the final
build (+1.45% and +1.54%). On the earlier deferred-frame build, the text
take gain became unresolved. All other decisions held. Recheck the
controls after integration, especially text get and null vector get.
These single-host results do not establish release readiness.

## What changed

Both versions cache the method at registration. Both also used a JNI local
frame on every item, even if the only reference argument was null. The
[0.5.1 trampoline](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/prebindgen-jni/src/jni/emit/callback.rs#L350-L400)
and [unchanged develop](https://github.com/milyin/prebindgen/blob/2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0/examples/perftest-kotlin/generated/bindings.rs#L1425-L1519)
differ elsewhere too. Removing avoidable frame work can recover the loss
without identifying the cause of the historical difference.

The first change (C) deferred opening the frame until the first string
was present. This recovered null delivery against 0.5.1 but cost 2.67%
and 2.79% on text against unchanged develop. This is why the final
[generator](../../../prebindgen-jni/src/callback.rs) (D) instead selects
a single [guarded local](../../../prebindgen-jni-runtime/src/callback.rs)
for a built-in void callback with just one reference argument, a string.

The [generated closure](../../perftest-kotlin/generated/bindings.rs#L1414-L1490)
keeps the guard alive through ownership commit and invocation. Null owns
nothing. Creation of any string, even empty text, immediately puts the
local under JNI's `AutoLocal`. It drops on success, error or panic before
the runtime reports and clears a callback exception. This also bounds
locals on attached workers. Multiple strings, other reference carriers,
custom argument converters and non-void results retain the eager frame.
The two handle monitors, pointer checks, per-row Rust loop, argument values,
Kotlin record construction and error path stay in place.

## Reproduction

Use the [fixed protocol](../README.md#protocol-fixed-before-timing) and
[common caller](../Bench.kt). The runs used a Ryzen 7 5800H under WSL2
Linux 6.18.58.1, Rust and Cargo 1.93.0, Kotlin 2.1.0, Temurin 17.0.21.1+2,
Python 3.14.9 and CPU 4. Use a fresh output directory with cached Cargo
dependencies. From the repository root with Java and Kotlin on PATH run

```sh
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
cargo test --offline --workspace
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --offline --workspace
python3 examples/record-generated.py --check
SANITIZE=1 python3 examples/check.py
bash examples/bench-jni-storage/item/reproduce.sh target/item
```

[reproduce.sh](reproduce.sh) archives the following revisions, uses the
saved A lock for 0.5.1 and B lock for all three develop builds and runs
`cargo build --locked --offline --release -p perftest-kotlin`. All newer
builds include the shipped handlers. No historical benchmark patches.
The guarded commit contains all code and generated snapshots. The
subsequent evidence commit adds only benchmark materials.

| Build | Revision | SHA-256 of libperftest_kotlin.so |
| --- | --- | --- |
| A · 0.5.1 | [5e149f869710dfb71162c5af854c20e3ccb44cef](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef) | `4aed688e713be7c8141882a176f0673c7e2df2eeb56827a5df4fc9037e76845a` |
| B · develop | [2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0](https://github.com/milyin/prebindgen/commit/2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0) | `c76e27315af76c594d80e6812583d5968bc7531a42e6db78c1ee8569bcecb2bd` |
| C · deferred frame | [fa6f5d516fffc75f50daf62c5f31d8c80c9b6a5b](https://github.com/milyin/prebindgen/commit/fa6f5d516fffc75f50daf62c5f31d8c80c9b6a5b) | `ff8531c419bb36da35a62a7565b8b33a59336a6b0fde8a6c9136ccc324b069ab` |
| D · guarded string | [8e23af62d5ca47cadb6ad2bc7e0674585b831372](https://github.com/milyin/prebindgen/commit/8e23af62d5ca47cadb6ad2bc7e0674585b831372) | `74fd982b4c7b5d4d1addeee7206d5580db70fb7d20cea4728e9969a745697fc8` |

| JAR | SHA-256 for A | SHA-256 shared by B, C and D |
| --- | --- | --- |
| Bench | `fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` | `382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc` |
| Rows | `9931ea3f2fe7b663cb44fbd537e02459eb9d353c614175f6ce856f64b2efde60` | `69ae53fb126c9e749c34a3c5a0c8f6386dac637a292cb5c9a1ad1f437fb0a756` |

## Correctness

The guarded change passed the workspace tests (827 passed, one C header
test also run separately by the boundary suite), Clippy with warnings
denied, formatting, all 519 generated snapshots and the sanitized
boundary suite. Checked JNI reported the two expected exceptions in
[the labelled recovery test](../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt).
Each throw was followed by further ordered callbacks and the same handler
was reused. Both monitors were held during delivery. Empty storage gave
zero calls. The existing stress test delivered 20,000 ordered rows with
10,000 labels. Both owners closed. The suite also exercised concurrent
close, isolated native workers and conversion failures. There were no
checked JNI local-reference warnings. Every storage comparison printed
only `OK` for both separate correctness launches, including batch order,
one empty batch, cleared getters and all closed flags. These checks do
not measure native leaks.

## Where the savings occur

[Rows.kt](Rows.kt) replaces the timing loop only for this diagnostic. It
keeps one storage and one registered item handler. An empty call takes
both locks, crosses JNI, checks both pointers and executes the empty
loop. It measures the fixed part as a group. One and 16 identical rows
add per-row dispatch, conversion, Kotlin reconstruction and the id sink.
Replacing null with text adds string work including the local frame on C.
None of these differences separately times a monitor, JNI transition or
allocation. Each JVM checks its id sum outside each batch.

[rows.py](rows.py) runs four ABBA/BAAB rounds per comparison with the
same CPU and JVM flags, ten warmup and nine timed passes, alternating
case order. Each pass makes 32,000 calls for the first three cases and
2,000 for 16 rows. Raw case indices 0–4 are the first five timing columns
below. The last two columns subtract the empty time from 16 null rows
or the 16 null rows from 16 text rows within each JVM, then divide by 16.
Values are medians over eight JVMs per build in ns. See [AB.csv](AB.csv),
[BC.csv](BC.csv) and [BD.csv](BD.csv). The AB diagnostic preceded
implementation. Both later comparisons use the same B caller and vary
the native library. Run `python3 examples/bench-jni-storage/item/rows.py`
to validate the raw files and print these rows.

| Pair | Build | Empty | 1 null | 1 text | 16 null | 16 text | Null per row | Extra for text per row |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| AB | A | 14.36 | 172.30 | 435.09 | 2332.40 | 6358.37 | 144.88 | 252.05 |
| AB | B | 16.79 | 168.03 | 400.39 | 2345.17 | 5826.00 | 145.56 | 216.88 |
| BC | B | 16.60 | 169.84 | 408.96 | 2414.98 | 5970.21 | 149.90 | 222.41 |
| BC | C | 16.51 | 136.42 | 410.49 | 1853.41 | 6176.88 | 114.80 | 270.02 |
| BD | B | 16.62 | 170.42 | 405.28 | 2390.54 | 5887.64 | 148.33 | 218.59 |
| BD | D | 16.46 | 141.75 | 381.30 | 1863.17 | 5659.57 | 115.41 | 236.01 |

With identical JVM bytecode, the two-handle empty call changed by less
than 0.2 ns between B and D. With null labels the final guard saved
about 33 ns per row over 16 rows and 29 ns on a single row. The savings
scale with callback count. Text costs more relative to the cheaper
null path, but its absolute times fell at both sizes. The deferred
frame in C had a higher 16-row text time than its B control.

The A/B diagnostic by itself did **not** reproduce the one-row loss from
the mixed workload. The call mix and warmup profile matter. Use the
complete comparisons for decisions.

## Full storage comparisons

Each [table](tables.md) comes from a separate run of [measure.py](../measure.py).
A and B in the CSV and table headers are **positions within that comparison**.
The first column of timings is the reference. Each run starts with checked
JNI on both sides, followed by two series of 16 balanced rounds, 128 fresh
JVMs and 13,824 timed batches. The artifact hashes are checked each round.
The same system ran the comparisons sequentially, without concurrent builds
or other benchmarks from this task. CPU affinity does not exclude host noise.

Values are medians of JVM medians in ns per complete public call. Positive
change means slower. Adjacent log ratios are averaged within a round.
The estimates use the median round and sign intervals use ranks 4 and 13
(97.87% per series assuming independent rounds and a common continuous
median). Both intervals and both order medians in both series must agree
for a gain or loss. Repeat columns show the median (maximum) absolute
percentage change between identical builds within rounds. No outliers
were removed. There is no simultaneous confidence claim over operations
and no equivalence threshold. To audit a table, run
`python3 examples/bench-jni-storage/summarize.py` with its CSV path,
adding `--pairs` for every round or `--late` to omit the first two
measured batches as a sensitivity check.

### Text get control

For a single get, [the generated Rust](../../perftest-kotlin/generated/bindings.rs#L818-L885)
uses `Default::default()` for an absent string. For an ordinary JNI object
this still creates null. For a guarded callback argument it creates an
empty guard. In the get wrapper the present branch and delivery are
unchanged. The exported get wrappers on B and D had identical instruction
listings after removing addresses, RIP-relative targets and Rust hash
suffixes (200 instructions each). That limited check says nothing about
the targets of indirect calls, code placement, JVM compilation or
interactions between timed cases. The timings do not establish which
of those effects, if any, contributed. To repeat with GNU objdump after
the script above, run

```sh
out=target/item
symbol=Java_io_prebindgen_perftest_JNINative_call_1labelled_1storage_1get_184d96ed809ad33ab
for name in original guarded; do
    objdump -d --no-show-raw-insn --disassemble="$symbol" \
      "$out/$name/B/target/release/libperftest_kotlin.so" |
      grep '^ ' |
      sed -E 's/^ *[a-f0-9]+:[[:space:]]+//;s/(0x[a-f0-9]+)\(%rip\).*/RIP/;s/[a-f0-9]+ </</;s/17h[a-f0-9]+E/17hE/' \
      > "$out/$name.get"
done
wc -l "$out"/*.get
diff -u "$out/original.get" "$out/guarded.get"
```

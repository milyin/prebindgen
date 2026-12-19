# JNI owned list input

[Task 1009](https://github.com/milyin/prebindgen/issues/1009) follows the
[initial list comparison](list-results.md). The caller still passes a
`List<Payload>` of 16 rows. Kotlin checks the count after every input and
compares the entire result after each echo or output. Rust still takes an
owned vector, observes it with `black_box`, returns its length and drops it.
Neither side caches input between calls.

## Reproduce

Run from the root of a clean checkout of this PR, with cached Cargo
dependencies. All builds used offline Cargo release defaults, rustc 1.93.0,
Kotlin 2.1.0 and Temurin 17.0.21.1+2 on one Ryzen 7 5800H under WSL2 Linux
x86-64. The CPU list selects four distinct physical cores here. Adjust it
for another machine. Finish building and checking before timing.

```bash
set -eu
bench=examples/bench-callbacks
work=$(mktemp -d)
git worktree add --detach "$work/main" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$work/develop" 124d1792a826f92f2dbb60e55f0607395b8a2ddb
git worktree add --detach "$work/candidate" bebe3cc0d8ae8a8882e22304476a2ad0e431ef10
for rev in main develop candidate; do
    python3 "$bench/run.py" --checkout "$work/$rev" --output "$work/ext-$rev" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
done
d="$work/ext-candidate"
kotlinc -cp "$d/bench.jar" "$bench/CheckInput.kt" -d "$d/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
    -cp "$d/bench.jar:$d/check-input.jar" CheckInputKt

variants=()
for suffix in '' Repeat; do
    for rev in main develop candidate; do
        variants+=(--variant "$rev$suffix=$work/ext-$rev")
    done
done
measure() {
    local suite=$1
    shift
    taskset -c 4,6,8,10 python3 "$bench/compare.py" "${variants[@]}" \
        --output "$work/$suite" --jvms 6 "$@"
}
measure inOnly --directions --iterations 800000 --only batchInNull
measure directions --directions --iterations 80000
measure outOnly --directions --iterations 160000 --only batchOutString
measure calls --calls --iterations 80000
for rev in develop candidate; do bash "$bench/probe-input.sh" "$work/ext-$rev"; done
for rev in main develop candidate; do git worktree remove "$work/$rev"; done
```

All three builds use the fixture at the candidate revision. Each passes a
separate checked JVM and a callback smoke test before comparison. The
additional [input check](CheckInput.kt) exercises the candidate's actual
`takeBatch` and `echoBatch` with single-read lists, empty and mixed lists,
reversed order, null and empty labels, Unicode, embedded NUL, frame growth,
malformed UTF-16 and reuse after errors.

## Reproduction and diagnosis

An initial two-build rotation on integrated develop reproduced the loss.
In the [directional suite](input-initial.json), unlabelled input rose
from 230 to 329 ns (+43.23% paired). [In isolation](input-isolated.json)
it rose from 222 to 289 ns (+30.13%). Use just main and develop, no
Repeat names and `--jvms 2` for these initial checks.

The original writer allocated the descriptor and immediately grew the
buffer to fit the rows. For a standalone handle-free list, the writer now
reserves that space from the snapshot count and checked layout. Simple
data classes with scalar and optional text fields write fixed fields and
presence flags first. If any text is present, a second pass over that
same snapshot appends it in row and field order. The original list is
read once. Required text and complex conversions keep their existing order.

The native copy now fills spare vector capacity directly. It validates the
array and used length before copying and checks for a JNI exception before
exposing initialized bytes. In the release disassembly of the old
`takeBatch`, each scalar read tested its own end offset for overflow and
frame bounds. A checked, constant-sized row view lets the compiler combine
these checks. String and nested row offsets still use the full frame.

[Diagnostic samples](input-parts.json) use a separate Linux-only
[probe](probe-input.sh) tied to these two generated wrappers. Each part
has one fresh JVM per build, ten warmups and nine batches of 50,000 calls
with absent labels. Medians in ns per list follow.

| Probe | Develop | Candidate | Work included |
| --- | ---: | ---: | --- |
| snapshot | 54.70 | 55.30 | Copy list structure, publish to a volatile field |
| pack | 191.26 | 190.52 | Snapshot and generated packing, publish writer to a volatile field |
| transfer | 69.37 | 51.50 | JNI entry and runtime copy of an already packed frame, observe bytes and check length |
| send | 163.10 | 119.78 | Send an already packed frame through the generated native entry, decode, observe and drop the vector, check count |
| full | 296.09 | 302.43 | Public wrapper and count check in the probe's own loop |

The transfer and send probes suggest savings both in copying and in
the rest of native input. Send also includes return handling. Subtracting
these timings would not give a pure decoder measurement. The volatile
writer escapes and the probe uses a different call site and error handler.
Packing alone showed little change, and the probe's full call did not
reproduce the gain seen with the original caller. These short probes
cannot establish how much each change contributes in the benchmark.

## Matched comparisons

The [isolated input](input-inOnly.json), [directional suite](input-directions.json),
[isolated labelled output](input-outOnly.json) and [ordinary calls](input-calls.json)
include every sample, artifact hashes and build metadata. Each suite rotates
six names through all six positions. The Repeat names use the identical
jar and native library. Each JVM uses a fixed 256 MiB heap, ten warmup and
nine timed batches. The two full suites use 5,000 lists per batch. The
isolated input and output use 50,000 and 10,000 respectively to give each
shorter suite more time to warm up.

Times are median [min, max] of 12 fresh JVM medians in ns per call.
Percentage changes are median [min, max] of 12 ratios paired by round and
repeat group, expressed as 100 × (new / old − 1). Positive means slower.
Noise is the absolute percentage shift in the median of each group of six
when rerunning the same artifacts, in build order. It estimates variation
on this host and is not a confidence interval.

| Case | 0.5.1 | Develop | Candidate | Develop vs 0.5.1 (%) | Candidate vs 0.5.1 (%) | Candidate vs develop (%) | Noise (%) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| batchInNull alone | 220.07 [213.18, 248.74] | 291.12 [281.07, 316.19] | 213.99 [208.11, 220.39] | +31.87 [+17.00, +43.94] | -3.70 [-11.40, -0.11] | -26.63 [-32.37, -24.12] | 0.28, 0.49, 0.96 |
| batchInNull | 228.38 [221.55, 269.12] | 330.17 [314.98, 352.00] | 219.12 [211.13, 256.87] | +43.14 [+30.80, +57.33] | -2.84 [-18.82, +10.90] | -33.28 [-37.94, -22.79] | 1.88, 3.41, 2.19 |
| batchInString | 5188.77 [5016.59, 5294.81] | 1908.96 [1807.00, 1982.84] | 1682.11 [1626.71, 1810.42] | -63.39 [-65.38, -60.95] | -66.83 [-68.42, -65.15] | -11.42 [-16.00, -0.92] | 0.11, 1.08, 2.41 |
| batchOutNull | 2780.78 [2695.03, 2959.46] | 542.42 [526.33, 562.43] | 533.91 [524.88, 600.78] | -80.79 [-81.70, -79.51] | -80.96 [-82.05, -78.69] | -1.62 [-3.95, +11.60] | 0.35, 0.15, 1.52 |
| batchOutString | 6594.49 [6450.30, 6846.60] | 1732.68 [1646.70, 1783.55] | 1760.88 [1664.13, 1947.86] | -73.84 [-74.99, -72.91] | -73.40 [-74.80, -70.56] | +2.97 [-5.73, +13.11] | 0.29, 1.89, 2.62 |
| batchOutString alone | 5514.06 [5324.45, 5760.05] | 1559.86 [1497.05, 1615.16] | 1556.64 [1524.38, 1623.12] | -71.83 [-73.01, -70.60] | -71.75 [-73.18, -69.97] | -0.48 [-3.65, +6.01] | 0.32, 1.16, 0.97 |
| echo | 6.39 [6.21, 6.44] | 7.66 [7.47, 7.84] | 7.64 [7.53, 7.81] | +20.71 [+15.96, +24.39] | +19.50 [+17.65, +24.04] | -0.36 [-3.08, +2.22] | 0.89, 0.78, 0.06 |
| payloadNull | 134.60 [129.39, 142.69] | 117.04 [114.97, 124.62] | 119.61 [113.26, 123.52] | -11.74 [-17.82, -6.09] | -12.23 [-16.13, -5.89] | +0.27 [-6.89, +6.09] | 0.75, 1.24, 1.00 |
| payloadString | 718.12 [696.86, 735.65] | 712.32 [681.28, 722.73] | 710.18 [686.36, 742.01] | -0.90 [-7.39, +2.90] | -0.97 [-6.55, +6.48] | -0.46 [-3.62, +4.05] | 1.23, 0.42, 0.58 |
| batchNull | 2488.47 [2428.88, 2552.65] | 821.77 [791.60, 867.90] | 720.18 [703.63, 757.32] | -66.95 [-68.79, -64.27] | -70.88 [-72.11, -69.08] | -12.81 [-17.02, -5.95] | 0.38, 0.92, 0.96 |
| batchString | 10602.51 [10316.98, 10949.12] | 3342.65 [3250.18, 3566.13] | 3230.83 [3097.45, 3286.25] | -68.52 [-69.96, -66.23] | -69.43 [-71.71, -68.41] | -3.26 [-7.98, +1.11] | 1.26, 0.07, 0.42 |

**Unlabelled input reached parity or better.** Isolated input took 214 ns
versus 220 ns on 0.5.1 and 291 ns on develop. It beat 0.5.1 in all 12
isolated pairs. In the full directional suite the paired change against
0.5.1 was −2.84%, within the largest same-build shift (3.41%). Individual
pairs went both ways. Every input pair beat develop, with and without text.

Both echoes beat 0.5.1 in every pair. Median times were 720 ns without
labels and 3,231 ns with labels. Labelled input alone improved 66.83%
against 0.5.1 and 11.42% against develop. The scalar echo remains 19.50%
slower than 0.5.1, tracked separately in
[task 1001](https://github.com/milyin/prebindgen/issues/1001).

**Output check.** Both output controls beat 0.5.1 in every pair. Compared
with integrated develop, labelled output took 2.97% longer in the suite
(maximum same-build shift 2.62%) and 0.48% less in isolation (maximum
shift 1.16%). The generated Rust and Kotlin `makeBatch` wrapper bodies
matched develop byte for byte. To check for a repeatable suite effect, I
ran [another six rounds](input-repeatDirections.json) on the same artifacts
after the ordinary calls. Use the same `measure` function and variants.

```bash
measure repeatDirections --directions --iterations 80000
```

| Case | 0.5.1 | Develop | Candidate | Develop vs 0.5.1 (%) | Candidate vs 0.5.1 (%) | Candidate vs develop (%) | Noise (%) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| batchInNull | 229.01 [217.68, 248.27] | 320.27 [305.52, 357.45] | 220.55 [213.12, 241.59] | +39.51 [+29.65, +46.20] | -2.80 [-13.92, +5.39] | -30.06 [-36.47, -24.36] | 0.43, 2.27, 2.41 |
| batchInString | 5149.00 [4902.86, 5458.09] | 1861.11 [1784.20, 1956.45] | 1679.56 [1580.77, 1766.17] | -63.29 [-66.08, -61.41] | -67.29 [-68.64, -65.31] | -10.31 [-15.26, -4.26] | 1.39, 1.37, 2.40 |
| batchOutNull | 2786.59 [2703.86, 2900.92] | 541.30 [523.48, 557.21] | 534.84 [505.32, 565.67] | -80.54 [-81.30, -79.87] | -80.97 [-82.22, -79.70] | -0.86 [-6.63, +3.23] | 0.55, 0.86, 2.14 |
| batchOutString | 6580.82 [6386.15, 6696.88] | 1723.95 [1659.82, 1853.69] | 1685.13 [1609.18, 1828.31] | -73.97 [-74.34, -71.30] | -74.26 [-75.72, -72.70] | -1.86 [-9.28, +4.98] | 2.23, 1.52, 0.45 |

The repeat again found faster input (−2.80% unlabelled and −67.29%
labelled against 0.5.1). Labelled output changed by −1.86% against
develop, within the largest same-build shift of 2.23%. The small slowdown
in the first suite did not repeat. These measurements do not identify
the cause of that variation or predict other list sizes and JVMs.

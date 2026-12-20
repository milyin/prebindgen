# Unlabelled JNI takeBatch with balanced launch order

## Isolated input

For the same 16 unlabelled rows, **the margin between integrated develop (B)
and 0.5.1 (A) remains unresolved.** The paired estimate favoured develop
in both series, by 1.95% and 1.05%. Only the first interval excluded
zero. Under the [prespecified protocol](#protocol-fixed-before-timing),
the larger upper endpoint was +0.138% (rounded). **A median slowdown of
0.14% or more is outside the simultaneous bound** for these two series
(at least 95% coverage under the stated assumptions).
This rules out a repeat of the [earlier 46.78% loss](list-results.md) under these conditions.
A small loss remains possible. The data establish neither equivalence nor
a repeatable improvement and provide no confirmed loss for a fix.

Both launch orders favoured develop in each series. The estimated gain
was 0.70 and 0.58 percentage points larger with 0.5.1 first. Omitting any
one round left each estimate negative. These checks do not identify a
cause for differences from the earlier unbalanced runs. Identical builds
also varied substantially, with median absolute repeat changes of
1.10–3.30% and individual changes up to 26.82%.

The bound applies to the median change across balanced rounds, without
a guarantee for any individual JVM, tail latency, other hosts or builds.
Shared host load, thermal drift or correlated rounds could weaken the
coverage assumption. Both series used the same machine and artifacts.
This comparison does not address shared storage or release readiness.

| Suite, case, series | A ns | B ns | Change % [interval] | B faster |
| --- | ---: | ---: | ---: | ---: |
| isolated batchInNull 1 | 226.67 [220.28, 299.75] | 224.72 [209.53, 269.57] | -1.948 [-2.898, -0.925] | 51/64 |
| isolated batchInNull 2 | 226.31 [220.13, 282.90] | 224.75 [214.07, 307.70] | -1.053 [-2.548, +0.138] | 40/64 |

| Suite, case, series | A first % | B first % | Omit one % | A repeat % | B repeat % |
| --- | ---: | ---: | ---: | ---: | ---: |
| isolated batchInNull 1 | -2.031 | -1.328 | [-1.964, -1.932] | 2.33 [0.06, 15.14] | 2.89 [0.01, 26.82] |
| isolated batchInNull 2 | -1.325 | -0.743 | [-1.056, -1.050] | 1.10 [0.00, 19.78] | 3.30 [0.00, 19.51] |

## Directional control

With all four cases in one JVM, unlabelled input was 2.51% and 2.62%
faster. Both intervals stayed below zero and both launch orders favoured
develop. Labelled input and both outputs were faster in all 16 rounds
of both series. These controls have shorter batches and a different mix
of calls. They do not narrow the isolated interval.

| Suite, case, series | A ns | B ns | Change % [interval] | B faster |
| --- | ---: | ---: | ---: | ---: |
| directions batchInNull 1 | 236.16 [229.75, 279.39] | 230.58 [220.76, 262.71] | -2.509 [-4.095, -0.354] | 13/16 |
| directions batchInNull 2 | 236.31 [225.77, 274.96] | 229.70 [223.51, 248.66] | -2.620 [-5.479, -1.866] | 14/16 |
| directions batchInString 1 | 5414.80 [5223.53, 5616.15] | 1776.93 [1700.39, 1846.84] | -67.249 [-67.741, -66.534] | 16/16 |
| directions batchInString 2 | 5407.40 [5217.57, 5584.39] | 1785.23 [1659.79, 1860.37] | -67.081 [-67.931, -66.554] | 16/16 |
| directions batchOutNull 1 | 2928.90 [2825.87, 3378.90] | 550.11 [523.85, 577.67] | -81.182 [-81.604, -80.801] | 16/16 |
| directions batchOutNull 2 | 2905.11 [2830.42, 3278.96] | 540.19 [530.20, 585.23] | -81.347 [-81.630, -81.071] | 16/16 |
| directions batchOutString 1 | 6975.37 [6761.57, 7495.32] | 1796.15 [1695.38, 2012.29] | -74.247 [-74.467, -73.736] | 16/16 |
| directions batchOutString 2 | 6893.47 [6786.02, 7602.50] | 1759.27 [1692.03, 1964.87] | -74.458 [-74.892, -73.984] | 16/16 |

| Suite, case, series | A first % | B first % | Omit one % | A repeat % | B repeat % |
| --- | ---: | ---: | ---: | ---: | ---: |
| directions batchInNull 1 | -3.466 | -1.900 | [-2.788, -2.230] | 3.93 [0.04, 14.76] | 4.63 [0.61, 13.91] |
| directions batchInNull 2 | -2.586 | -2.379 | [-3.026, -2.211] | 1.92 [0.19, 10.26] | 2.67 [0.25, 7.01] |
| directions batchInString 1 | -67.032 | -67.145 | [-67.250, -67.247] | 1.47 [0.03, 4.00] | 1.23 [0.52, 5.96] |
| directions batchInString 2 | -67.299 | -67.252 | [-67.318, -66.843] | 2.04 [0.12, 5.15] | 2.40 [0.04, 10.78] |
| directions batchOutNull 1 | -81.181 | -80.969 | [-81.202, -81.161] | 1.19 [0.02, 14.11] | 2.64 [0.82, 7.34] |
| directions batchOutNull 2 | -81.229 | -81.644 | [-81.394, -81.299] | 2.28 [0.11, 13.62] | 2.40 [0.44, 8.58] |
| directions batchOutString 1 | -74.099 | -74.125 | [-74.292, -74.202] | 1.66 [0.44, 9.43] | 4.60 [0.73, 12.89] |
| directions batchOutString 2 | -74.591 | -74.624 | [-74.512, -74.404] | 0.76 [0.03, 9.07] | 3.10 [0.12, 8.36] |

## Reading the data

[Raw batches](balanced.csv) are in launch order, with one row per JVM and
case. Position resets at each round. `ns1` through `ns9` are integer
elapsed times. Divide their median by `calls` to get ns per complete
16-row call. Each isolated batch has 50,000 calls, each directional batch
5,000 per case. With warmups, the final JVM sink is 950,000 or 380,000
respectively. The control alternates forward and reverse case order by
batch, starting forward for the first measured batch.

* A and B show median [min, max] across JVM medians. **Change** combines
  adjacent pairs as specified in the [original protocol](https://github.com/milyin/prebindgen/commit/27dce499ed0b2be3919683346db3ff8e95d2db94).
  B faster counts rounds with negative scores.
* The isolated interval uses sorted ranks 23 and 42 of 64 (98.31%
  coverage per series under the sign model). Control intervals use ranks
  4 and 13 of 16 (97.87% each). The simultaneous bound covers the two
  primary medians only. Batches and repeat JVMs within one round do not
  add independent observations to the interval.
* A first and B first show median log ratios transformed to percentages
  separately by launch order. Omit one gives the minimum and maximum
  after dropping each whole round in turn. Repeat columns show median
  [min, max] of 100 × |second / first − 1| within each round for the
  same bytes. This describes scatter and does not define a tolerance.

I checked all 9,216 timed batches across 640 fresh JVMs against the logs
and runner JSON, including the outliers. The 1,024 case medians, case
order, counts and sink totals matched. Each series has 64 pairs per order
in isolation and 16 per order for each directional case. The runner
checked artifact hashes before and after each four-JVM round. All 160
rounds used the same two sets of artifact hashes.

## Protocol fixed before timing

[Task 1027](https://github.com/milyin/prebindgen/issues/1027) follows the
[integrated comparison](integrated.md). Use its unchanged fixture and tools,
clean 0.5.1 (`5e149f869710dfb71162c5af854c20e3ccb44cef`, A) and clean
develop (`421ff0d7a835a158f01f98332cc0112ded04da2a`, B). Build once per
revision, validate separately and reuse the exact same artifacts throughout.

* Run two separate series, each with **64 isolated rounds** followed by
  **16 directional control rounds**. Use 800,000 iterations with
  `--directions --only batchInNull` and 80,000 with `--directions`,
  respectively. Keep the 256 MiB heap, CPUs 4,6,8,10, ten warmup and nine
  timed batches per case. Keep every sample. No adaptive stopping.
* Each round runs four fresh JVMs sequentially. Alternate ABBA and BAAB
  starting with ABBA in series 1 and BAAB in series 2. Compare positions
  1–2 and 3–4 as adjacent pairs. Each build repeats once per round.
* Take each JVM's median ns per 16-row call. For each pair form the log
  ratio log(B/A). Average both log ratios in the round to give each order
  equal weight. Estimate the median of those independent round scores.
  Transform scores back with 100 × (exp(score) − 1). Positive means slower.
* Use a two-sided sign interval for the population median in each series.
  Take the largest rank index k with twice the fair binomial lower tail
  through k−1 at most 0.025, using sorted scores k and n+1−k (one-based).
  This gives at least 95% simultaneous coverage for the two primary
  medians by the union bound, assuming independent rounds with a stable
  median within each series. Use the larger upper endpoint to bound
  slowdown across both. Treat controls separately as descriptive.
* Call a loss repeatable only if both isolated intervals lie above zero,
  an improvement only if both lie below. Otherwise leave the margin
  unresolved. Show both pair orders separately, same-build absolute
  repeat changes, and the range of estimates omitting one round at a time.
  Do not set a release threshold or infer equivalence.

## What ran

One Ryzen 7 5800H under WSL2 Linux x86-64, rustc 1.93.0, offline Cargo
release defaults without overrides, Kotlin 2.1.0, Temurin 17.0.21.1+2,
`-Xms256m -Xmx256m`. The affinity mask selected one thread on each of
four cores. No builds or JNI checking ran during measurement.

I inspected generated Kotlin and Rust in each fixture's
`target/release/build/callback-bench-*/out` and checked the compiled
`bench.JNINative` signatures and caller with `javap`.

* 0.5.1's `kotlin/bench.kt` allocates a native vector, pushes each row
  with `payloadVecPush` and calls `takeBatch(long, Object)`. The Rust
  binding takes the vector with `mem::take`. Kotlin frees the emptied
  holder in `finally`.
* Develop's `kotlin/bench/Functions.kt` snapshots with `toList()`, writes
  fields and label presence flags with `BulkWriter` and skips the text
  pass when all labels are absent. `call_take_batch_c11b6203b0815d57`
  receives a byte array, used length and return capture. In `bindings.rs`,
  `bulk::input` and `Reader` supply the checked rows for an owned vector.
* Both call the same [Rust operation](flat.rs#L93-L98). It observes the
  vector with `black_box`, returns its length and drops it. The
  [Kotlin loop](CallbackBench.kt#L47-L67) reuses the same 16 null-label
  rows with IDs 1000–1015 and checks each result against 16 inside the
  timer. It checks both output lists for equality in the control suite.

[run.py](run.py) passed a separate `-Xcheck:jni` JVM for each build
(`CHECK OK`, no warnings) and a short callback smoke test. Develop also
passed [CheckInput.kt](CheckInput.kt) with JNI checking (`INPUT OK`),
including single-read, empty, reversed and mixed inputs, Unicode, invalid
UTF-16, handler recovery and reuse.

### Artifact identity

The fixture SHA-256 over `flat.rs`, `bindings.rs` and `CallbackBench.kt`
concatenated in order was
`c23bd3f6839c3ea08ddb7b3bf8074ad7548318e245a2529fff591f6713c11f6b`
on both builds. These hashes identify this run. Rebuilding in a different
location can change the native hashes.

| SHA-256 | main (0.5.1) | develop |
| --- | --- | --- |
| bench.jar | `35b477ab2c595003578569888f04a499a977d0c2e511d08067dfc2169aaf226d` | `5f1518fd9061408f2f9397da9f3ec4d10b1d69100cca04b0a3cde39a8691e865` |
| libcallback_bench.so | `c5fc8a119ae903d3c2a0606729fb8e3e75018ee116584f11dea1946949a53c83` | `af99744b054293e60da1fb736bff57e656008f22fbdff0986eee74c7625714a3` |
| Cargo.lock | `2eb16beb168e2fa479181abc237644646e667e89aa4e503e61e676d8213d850d` | `a36277256ff23aa0f7f164fd6c13f9f82d321efc13ca93a9569d723dfa15b08b` |

## Reproduce

From the repository root, `python3 examples/bench-callbacks/balanced.py`
validates the [CSV](balanced.csv) and recalculates the tables. Add
`--rounds` to print the two adjacent changes in chronological order and
the combined score in percent for every round. Use Python 3.10 or later.

For new measurements use Bash, the tools above on PATH and cached Cargo
dependencies. Adjust CPU affinity to suit the host. Each [compare.py](compare.py)
invocation runs two rotations of two builds, forming one independent
round for analysis. Finish validation before launching the series.

```bash
set -eu
w=$(realpath "$(mktemp -d ../measure.XXXXXXXX)")
b=examples/bench-callbacks
export KOTLINC="$(command -v kotlinc)"
git worktree add --detach "$w/main" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$w/develop" 421ff0d7a835a158f01f98332cc0112ded04da2a
for n in main develop; do
    d="$w/build-$n"
    python3 "$b/run.py" --checkout "$w/$n" --output "$d" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
    javap -p -s -classpath "$d/bench.jar" bench.JNINative
    javap -p -c -classpath "$d/bench.jar" CallbackBenchKt | grep -A3 'takeBatch:'
    sha256sum "$d/bench.jar" "$d/target/release/libcallback_bench.so" "$d/fixture/Cargo.lock"
done
d="$w/build-develop"
kotlinc -cp "$d/bench.jar" "$b/CheckInput.kt" -d "$d/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
    -cp "$d/bench.jar:$d/check-input.jar" CheckInputKt
for s in 1 2; do
    for suite in isolated directions; do
        rounds=64
        opts=(--iterations 800000 --only batchInNull)
        if [[ $suite == directions ]]; then
            rounds=16
            opts=(--iterations 80000)
        fi
        for ((r=1; r<=rounds; r++)); do
            names=(main develop)
            if (( (r+s)%2 )); then names=(develop main); fi
            out="$w/$s-$suite-$r"
            taskset -c 4,6,8,10 python3 "$b/compare.py" \
                --variant "${names[0]}=$w/build-${names[0]}" \
                --variant "${names[1]}=$w/build-${names[1]}" \
                --jvms 2 --directions "${opts[@]}" --output "$out" > "$out.log"
        done
    done
done
python3 "$b/balanced.py" --export "$w" "$w/balanced.csv"
for n in main develop; do git worktree remove "$w/$n"; done
```

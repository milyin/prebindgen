# JNI timings after integrating list, scalar and retained callback changes

[Task 1022](https://github.com/milyin/prebindgen/issues/1022) compares
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
with [integrated develop](https://github.com/milyin/prebindgen/tree/1a74bff075bc3a4ae70455e647c66e2a2aac1b4f).
This includes both the [list input changes](input-results.md) and the
[scalar and callback changes](https://github.com/milyin/prebindgen/pull/1018).

## Findings

* **Retained callbacks improved.** Median paired time fell 17.00% for
  scalar, 15.50% for borrowed record and 21.69% for owned handle. All
  three won every pair and had disjoint JVM median ranges. The earlier
  gains survived integration even though their sizes differ across runs.
* **List echoes, labelled input and all output controls improved.**
  The 16-row echo gains were 71.16% without labels and 69.93% with
  labels. Labelled input took 66.15% less time. Unlabelled output took
  81.26% less, labelled output 74.77% less in the suite and 71.97% less
  alone. These results retain the large gains seen in the earlier list
  comparison. They apply to the generated owned-vector API.
* **Both scalar lengths improved.** The 19.50% slowdown in the earlier
  list build did not persist. Short echo took 4.44% less time in the first
  suite (14/16 wins) and 6.50% less on repeat (16/16). Long echo fell from
  6.66 to 6.11 ns, winning 16/16. The first short run shows why a single
  JVM can give a different answer.
* **The unlabelled single improved.** It won 16/16 twice, with paired
  changes of −8.88% and −12.56%. **The labelled single showed a small
  repeatable advantage on this host.** It won 12/16 and 13/16, with
  changes of −1.80% and −1.28%. Both exceed the corresponding repeat
  shifts, but the ranges overlap and seven pairs went the other way.
  The earlier possible labelled slowdown did not recur here.
* **Unlabelled input remains inconclusive.** In the directional suite,
  −0.22% (9/16) was within repeat noise and −4.11% (13/16) favoured
  develop on rerun. In isolation, +0.09% (8/16) and +0.31% (7/16)
  slightly favoured 0.5.1. Both shifts were smaller than the variation
  between identical artifacts in at least one group of each run.
  The earlier isolated 3.70% gain is missing here. These data establish
  neither a reliable regression nor equivalence. Treat this operation
  separately if a decision depends on that small margin.

I found no reproducible slowdown against 0.5.1. These single-host
measurements cannot establish release readiness or predict other JVMs,
list sizes, borrowed APIs or production throughput.

## Reading the comparison

Each suite ran eight rounds. The starting order was `main`, `develop`,
`mainRepeat`, `developRepeat`, shifted left one place each round.
The repeat names point to the exact same artifacts. Each position starts
a fresh JVM with ten warmup and nine timed batches per case. No builds or
JNI checking ran during timing. Each case thus has 16 JVM medians per build.

* Times are median [min, max] of those JVM medians, in ns per complete
  call or callback. A list call covers 16 rows.
* Paired % is median [min, max] of 100 × (develop / main − 1), matching
  round and repeat slot. Negative means faster. Wins count faster pairs.
* Noise gives the signed percentage shift from the first name's median to
  the repeat name's median for 0.5.1 and develop respectively. This shows
  variation on the same bytes. It is not a confidence interval.

The second runs repeat whole suites with the same counts, order and
artifacts. They check the short scalar, labelled single and unlabelled
input comparisons without changing the mix of operations. I also repeated
isolated unlabelled input independently. Each row stands on its own.

| Suite and case | 0.5.1 | Integrated | Paired % | Wins | Noise % (old, new) |
| --- | ---: | ---: | ---: | ---: | ---: |
| calls echo | 6.64 [6.51, 6.79] | 6.28 [6.09, 7.54] | -4.44 [-9.64, 13.52] | 14/16 | +0.35, +2.68 |
| calls payloadNull | 137.23 [133.93, 151.40] | 125.63 [122.73, 131.38] | -8.88 [-16.55, -4.87] | 16/16 | -0.95, +1.12 |
| calls payloadString | 753.12 [734.91, 778.69] | 741.59 [729.29, 773.46] | -1.80 [-6.26, 3.38] | 12/16 | +0.13, +0.56 |
| calls batchNull | 2738.67 [2665.05, 2854.39] | 784.53 [748.99, 822.28] | -71.16 [-73.19, -69.73] | 16/16 | +0.08, -1.31 |
| calls batchString | 11127.61 [10884.01, 11414.21] | 3348.86 [3265.22, 3457.12] | -69.93 [-71.11, -68.67] | 16/16 | +0.04, +0.41 |
| directions batchInNull | 232.77 [230.74, 246.46] | 234.16 [228.89, 259.35] | -0.22 [-4.60, 8.70] | 9/16 | +1.43, +0.09 |
| directions batchInString | 5243.15 [5136.75, 5327.58] | 1789.11 [1698.09, 1876.15] | -66.15 [-67.81, -64.27] | 16/16 | +0.42, +1.57 |
| directions batchOutNull | 2910.15 [2835.46, 2993.14] | 547.07 [528.30, 572.35] | -81.26 [-82.17, -80.16] | 16/16 | +0.48, -1.67 |
| directions batchOutString | 6946.94 [6792.88, 7047.34] | 1743.67 [1690.91, 1846.53] | -74.77 [-75.94, -73.53] | 16/16 | -0.08, +2.47 |
| callbacks scalar | 114.37 [111.46, 118.73] | 94.88 [92.93, 98.02] | -17.00 [-19.99, -14.04] | 16/16 | +0.12, +0.19 |
| callbacks record | 122.02 [118.82, 125.55] | 103.06 [101.57, 105.07] | -15.50 [-19.01, -12.57] | 16/16 | +0.18, -0.32 |
| callbacks owned | 144.33 [141.32, 152.15] | 113.16 [109.31, 125.61] | -21.69 [-27.24, -14.53] | 16/16 | -0.98, +2.19 |
| inOnly batchInNull | 225.58 [222.30, 266.35] | 225.96 [216.51, 240.64] | 0.09 [-15.33, 6.58] | 8/16 | -0.14, -0.07 |
| outOnly batchOutString | 5877.75 [5784.07, 5991.73] | 1641.74 [1580.07, 1739.38] | -71.97 [-73.31, -70.97] | 16/16 | -0.02, +0.42 |
| long echoLong | 6.66 [6.60, 6.70] | 6.11 [6.07, 6.33] | -8.27 [-9.16, -4.33] | 16/16 | +0.37, +0.21 |

### Same-workload repeats

| Suite and case | 0.5.1 | Integrated | Paired % | Wins | Noise % (old, new) |
| --- | ---: | ---: | ---: | ---: | ---: |
| calls2 echo | 6.60 [6.52, 6.77] | 6.17 [5.97, 6.41] | -6.50 [-9.13, -3.41] | 16/16 | +0.39, +0.38 |
| calls2 payloadNull | 140.96 [135.40, 152.34] | 123.75 [121.54, 129.89] | -12.56 [-14.95, -8.08] | 16/16 | +1.36, -1.82 |
| calls2 payloadString | 743.69 [733.59, 786.41] | 734.16 [725.61, 749.34] | -1.28 [-6.21, 0.85] | 13/16 | +0.03, -0.01 |
| calls2 batchNull | 2759.81 [2692.18, 2869.69] | 774.23 [722.27, 812.10] | -72.16 [-73.39, -70.55] | 16/16 | +0.09, -1.66 |
| calls2 batchString | 11119.77 [10980.75, 11461.54] | 3389.58 [3219.15, 3503.68] | -69.53 [-70.98, -68.91] | 16/16 | +0.07, +1.04 |
| directions2 batchInNull | 234.81 [230.32, 277.23] | 228.53 [220.64, 246.27] | -4.11 [-19.65, 5.17] | 13/16 | +1.32, -2.65 |
| directions2 batchInString | 5284.18 [5056.76, 5369.34] | 1762.38 [1714.46, 1887.66] | -66.31 [-67.52, -64.16] | 16/16 | +0.62, -1.57 |
| directions2 batchOutNull | 2947.38 [2815.46, 3278.48] | 545.96 [518.43, 563.47] | -81.56 [-83.99, -80.58] | 16/16 | +0.53, -0.45 |
| directions2 batchOutString | 6958.14 [6826.19, 7571.60] | 1774.12 [1710.35, 1887.18] | -74.54 [-77.00, -72.82] | 16/16 | +0.05, +2.55 |
| inOnly2 batchInNull | 224.88 [219.75, 263.03] | 226.41 [216.44, 235.78] | 0.31 [-17.71, 5.28] | 7/16 | +2.08, -1.50 |

## What ran

On one Ryzen 7 5800H under WSL2 Linux x86-64 I used rustc 1.93.0, offline
Cargo release defaults without overrides, Kotlin 2.1.0, Temurin 17.0.21.1+2
and a fixed 256 MiB heap. Each checkout was clean and had its own build
directory. Both used the same [caller](CallbackBench.kt), [Rust
operations](flat.rs) and [binding declarations](bindings.rs) from the
integrated revision. The runner selects the appropriate declaration crate.

I inspected the emitted `bindings.rs` and Kotlin under each fixture's
`target/release/build/callback-bench-*/out` and checked the compiled
`bench.JNINative` signatures.

* **Scalar.** The 0.5.1 wrapper in `kotlin/bench.kt` resets a thread-local
  error sink. Integrated `kotlin/bench/Functions.kt` reserves the first
  empty capture directly in thread-local storage, uses a pool on reentry
  and releases in `finally`. Both pass a long and an error receiver and
  return a long. Short echo runs in the calls suite. Long echo runs the
  same compiled loop alone. With this caller, `javap` locates it at
  `calls$lambda$26(int)` in both jars. The earlier
  [scalar comparison](https://github.com/milyin/prebindgen/pull/1018)
  used a different lambda number. The timer surrounds the loop and all
  equality checks. Reflection happens outside it.
* **Payload and lists.** Both pass five fields separately for a single payload.
  The old wrapper supplies a builder, while the integrated wrapper
  reconstructs the result from a typed capture. For 16 rows, 0.5.1 pushes
  each row into a native vector and folds returned rows into an ArrayList.
  Integrated Kotlin snapshots once, writes fields and presence flags,
  then appends any text from that snapshot. Input crosses as a byte array
  and used length, output as a byte array decoded by `BulkReader`.
  Unlabelled rows have null labels. Labelled rows use `payload-1000`
  through `payload-1015`. Kotlin reuses inputs and checks every echo and
  output for equality. For input, Rust observes the owned
  vector with `black_box` and drops it. Kotlin checks the returned count.
  Output clones a prebuilt vector. The one-way timings cannot be added to predict echo.
* **Retained callbacks.** Rust times only the loop inside each fire call,
  after registration and method lookup. The scalar passes one long, the
  borrowed record copies two longs into a Kotlin record, and the owned
  case transfers a boxed handle by address and closes it in `finally`.
  The timed owned handler only counts deliveries. For these three void methods
  (`(J)V`, `(JJ)V`, `(J)V`), 0.5.1 pushes a 16-slot local frame per call.
  Integrated code uses [`with_primitive_args`](../../prebindgen-jni-runtime/src/callback.rs)
  without a frame. Inspection confirms which paths ran. This two-build
  comparison cannot attribute a delta to any single change.

## Checks outside timing

* For each release jar, [run.py](run.py) passed a separate `-Xcheck:jni`
  process and a callback smoke run. Each checked process exercised all three
  callbacks and both call suites, read 32 owners during delivery, then
  checked rejection for each automatically closed owner and a closed handler.
* The integrated jar passed [CheckInput.kt](CheckInput.kt) with JNI checking.
  It covers single-read, empty, reversed and mixed lists, embedded NUL,
  Unicode, large labels, malformed UTF-16, handler recovery and successful
  reuse. This check targets the packed API.
* On integrated develop, the sanitized [stock boundary suite](../check.py)
  passed. Its checked JVMs exercise [nested error handlers](../covertest-kotlin/kotlin/io/prebindgen/covertest/Results.kt)
  that throw, unwind and reuse the capture, [retained captures and native
  threads](../covertest-kotlin/kotlin/io/prebindgen/covertest/SourceCallbacks.kt),
  shared borrow reentry and concurrent close. The throwing callback still
  received four calls on the caller thread and four on a worker.
  The [isolated worker](../covertest-kotlin/kotlin/io/prebindgen/covertest/IsolatedWorker.kt)
  reported the intentional first exception and delivered the second row on
  the same attached thread. All 200 generated batches passed with zero live
  resources. The retained payload exception was also reported as expected.
  There were no JNI boundary warnings. These broader checks exercise
  separate debug fixtures on develop.

### Measured artifacts

Fixture SHA-256 from both `results.json` files
(`flat.rs`, `bindings.rs`, `CallbackBench.kt` concatenated in that order)
was `c23bd3f6839c3ea08ddb7b3bf8074ad7548318e245a2529fff591f6713c11f6b`.
These hashes identify the measured files. Independent rebuilds can differ.

| SHA-256 | main (0.5.1) | develop |
| --- | --- | --- |
| bench.jar | `35b477ab2c595003578569888f04a499a977d0c2e511d08067dfc2169aaf226d` | `5f1518fd9061408f2f9397da9f3ec4d10b1d69100cca04b0a3cde39a8691e865` |
| libcallback_bench.so | `388e729a892f34f7d13e6ba04096bdef6026722ea00196296dc1e24983dba5b5` | `2232d075a2b4df93998c065026bd8df9243fd783b7219b13713f4eb8702f04cf` |
| Cargo.lock | `2eb16beb168e2fa479181abc237644646e667e89aa4e503e61e676d8213d850d` | `a36277256ff23aa0f7f164fd6c13f9f82d321efc13ca93a9569d723dfa15b08b` |

## Reproduce

Use Bash from the repository root with the tools above on PATH and Cargo
dependencies cached. The CPU list selects one thread on each of four
physical cores here. Adjust for another host. Finish compilation and
validation before starting [compare.py](compare.py).

```bash
set -eu
w=$(realpath "$(mktemp -d ../measure.XXXXXXXX)")
b=examples/bench-callbacks
export KOTLINC="$(command -v kotlinc)"
git worktree add --detach "$w/main" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$w/develop" 1a74bff075bc3a4ae70455e647c66e2a2aac1b4f
for n in main develop; do
    python3 "$b/run.py" --checkout "$w/$n" --output "$w/build-$n" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
done
CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g" SANITIZE=1 python3 examples/check.py
cat > "$w/Echo.java" <<'JAVA'
public class Echo {
    public static void main(String[] args) throws Exception {
        var echo = Class.forName("CallbackBenchKt").getDeclaredMethod("calls$lambda$26", int.class);
        echo.setAccessible(true);
        for (int i = -10; i < 9; i++) {
            long ns = (long) echo.invoke(null, 1600000);
            if (i >= 0) System.out.println(ns);
        }
    }
}
JAVA
javac "$w/Echo.java"
for n in main develop; do
    d="$w/build-$n"
    javap -p -c -classpath "$d/bench.jar" CallbackBenchKt |
        sed -n '/calls\$lambda\$26(int);/,/lreturn/p'
    javap -p -classpath "$d/bench.jar" bench.JNINative
    sha256sum "$d/bench.jar" "$d/target/release/libcallback_bench.so" "$d/fixture/Cargo.lock"
done > "$w/inspect"
d="$w/build-develop"
kotlinc -cp "$d/bench.jar" "$b/CheckInput.kt" -d "$d/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
    -cp "$d/bench.jar:$d/check-input.jar" CheckInputKt
names=(main develop mainRepeat developRepeat)
variants=()
for n in "${names[@]}"; do
    variants+=(--variant "$n=$w/build-${n%Repeat}")
done
measure_suite() {
    local suite=$1
    shift
    taskset -c 4,6,8,10 python3 "$b/compare.py" "${variants[@]}" \
        --output "$w/$suite" --jvms 8 "$@" > "$w/$suite.log"
}
measure_suite calls --calls --iterations 80000
measure_suite directions --directions --iterations 80000
measure_suite callbacks --iterations 200000
measure_suite inOnly --directions --iterations 800000 --only batchInNull
measure_suite outOnly --directions --iterations 160000 --only batchOutString
mkdir "$w/long"
for ((i=0;i<8;i++)); do
    for ((j=0;j<4;j++)); do
        n=${names[$(((i+j)%4))]}
        d="$w/build-${n%Repeat}"
        taskset -c 4,6,8,10 java -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
            -cp "$w:$d/bench.jar" Echo > "$w/long/run-$i-$n.log"
    done
done
measure_suite calls2 --calls --iterations 80000
measure_suite directions2 --directions --iterations 80000
measure_suite inOnly2 --directions --iterations 800000 --only batchInNull
for n in main develop; do git worktree remove "$w/$n"; done
```

## Raw data and arithmetic

[All timed batches](integrated.csv) are in launch order, with one row per
JVM and case. `round` and `position` start at 1 within each suite.
`operations` is the count per batch. `ns1` through `ns9` are integer elapsed
times before division. `median_ns_per_op` is their median divided by that
count. The callback suite uses 200,000 invocations per batch per case.
Short scalar and singles use 80,000 calls, long scalar 1,600,000. Lists
use 5,000 calls, isolated input 50,000 and isolated output 10,000.

I checked all 7,200 timed samples across 288 fresh JVMs against their
logs, including outliers. I verified the artifact hashes again after the
last comparison. No batch or JVM was removed.

The caller checks the sum of scalar arguments, the sum of both record
fields and the owned count after every batch, including warmup. Expected
final totals per JVM are 1,140,001,900,000 for callbacks, 4,750,000 for
calls, 380,000 for directions, 950,000 for isolated input and 190,000
for isolated output. Long echo checks every scalar result directly and
returns only elapsed times. The other suites also check operation counts
and final totals in the comparison runner.

To recalculate the tables, run this Python from the directory containing
the CSV.

```python
import csv
from statistics import median

groups = {}
with open("integrated.csv") as f:
    for row in csv.DictReader(f):
        key = row["suite"], row["case"]
        group = groups.setdefault(key, {})
        i = int(row["round"])
        ns = [int(row[f"ns{j}"]) for j in range(1, 10)]
        m = median(ns) / int(row["operations"])
        assert m == float(row["median_ns_per_op"])
        group[row["variant"], i] = m

def spread(xs):
    return f"{median(xs):.2f} [{min(xs):.2f}, {max(xs):.2f}]"

def change(a, b):
    return 100 * (b / a - 1)

for (suite, case), group in groups.items():
    def values(name):
        return [group[name + suffix, i] for suffix in ("", "Repeat") for i in range(1, 9)]
    old, new = values("main"), values("develop")
    paired = [change(a, b) for a, b in zip(old, new)]
    noise = [change(median(x[:8]), median(x[8:])) for x in (old, new)]
    print(f"| {suite} {case} | {spread(old)} | {spread(new)} | {spread(paired)} | "
          f"{sum(x < 0 for x in paired)}/16 | {noise[0]:+.2f}, {noise[1]:+.2f} |")
```

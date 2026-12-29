# Reproduce the Kotlin single-read study

From the repository root, replay all attempts with Python 3.11 or newer.
The tests also exercise altered sinks, call counts, caller hashes,
load order, host exclusions, missing retries and conflicting directions.

```sh
set -eo pipefail
base=examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/clone
here="$base/jni-get"
python3 -B "$here/reads.py" | diff -u "$here/tables.md" -
(cd "$here" && python3 -B -m unittest -q test_reads)
```

The [preceding study](../release/method.md) lists the four earlier
replays and tests. The original observation can be checked separately
with the mixed [batch reader](../../../../../../../../../bench-jni-storage/summarize.py).

```sh
for window in '' --late; do
    python3 -B examples/bench-jni-storage/summarize.py $window --pairs \
        "$base/release/results/B-mixed-1/results.csv" | grep '^get-null '
done
```

## Freeze three releases

Use the [matched build environment](../release/method.md#freeze-the-inputs)
with both historical commits, the cached dependencies for both lockfiles
and an empty absolute directory named by `ROOT` (86 bytes before adding
`/cache`). The source path is 106 bytes, Cargo home 92. Use upstream
Linux x86-64 rustc 1.93.1 (`01f6ddf75`), Cargo 1.93.1 (`083ac5135`),
binutils 2.46, Kotlin/JVM 2.1.0 and Temurin 17.0.21.1+2. Leave
compiler and profile overrides unset.

```sh
export ROOT CARGO_HOME="$ROOT/cache" LC_ALL=C
out="$ROOT/inline-row-jni"
bash "$base/release/build.sh" "$out"
git diff 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a 47276e60cb811d0556a6f8c14446cb30e0584823
bash "$here/prepare.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
```

[Build](../release/build.sh) recreates the [pins](pins) using a temporary
index. A is 0.5.1, B is pinned develop and D is the explicit label-first
clone with `#[inline]`. The diff above isolates the attribute relative
to the unhinted experiment. Each fresh archive occupies the same path
in turn. Cargo uses three jobs, incremental builds disabled, locked
offline dependency trees and locked offline release builds of
perftest-kotlin followed by perftest-c with
`--config profile.release.build-override.opt-level=3`. The modern
dependencies and generated outputs must match between builds. Compare
regenerated files with each archive, including legacy in-place outputs.

[Preparation](prepare.sh) requires the full [linked listing](entries.txt)
to match the [previous inspection](../release/linked.py) before running
[caller checks](../release/check.sh). Addresses and call offsets are
hexadecimal, sizes decimal. The shape is a truncated hash of instruction
offsets and normalized disassembly. Displacements and external addresses
are removed. Direct calls and RIP-relative slots with relative relocations
identify selected destinations. This cannot tell how often a branch ran.
The [layout probe](layout.csv) checks size, alignment and all field offsets.

The [mixed caller](../../../../../../../../../bench-jni-storage/Bench.kt)
and its jar are unchanged. The isolation build appends [Get.kt](Get.kt)
to the shared prefix of that source through the measurement helper.
It uses the same [compiler script](../../../../../../../../../bench-jni-storage/compile.sh)
and generated Kotlin. Each workload compiles once per API. B and D share
the exact same jar for each workload. The isolated callers link back to
the original build directories. The [manifest](sha256.txt) records both
sets of sources and jars, libraries, dependencies and checks.

Separate checked JNI runs exercise [absence, snapshots, input reuse,
retained deliveries and recovery](checks.txt). The expected exceptions
come from callbacks that fail twice before succeeding. The extra
[read checks](get/checks.txt) require two distinct snapshots for each
label, a different replacement, reuse of the seed and unchanged values
after close. Both workloads run their own checked preflights again
before timing.

## Collect the three comparisons

The host ran Linux 7.0.0-56-generic x86-64, Intel Core i7-7700K,
powersave governor with turbo enabled, glibc 2.43 and Python 3.14.9.

```sh
python3 -B "$here/reads.py" --time "$out"
(cd "$out" && sha256sum -c sha256.txt)
```

[Runner](reads.py) uses one frozen set of builds. First repeat mixed
calls against pinned develop. Then run only single reads against pinned
develop and separately against 0.5.1. No other comparison is timed.
Directory prefixes B and A name the actual control. **In the batch CSVs
and AB/BA columns**, A denotes that control and B denotes the hint.
The load files use the original build letters A, B and D.

Use the [same host filter](../jni/compare.py). Wait for the host, CPU 0
and CPU 4 each to reach 80% idle over 15 seconds. The
[sampler](../../../../../../../../../bench-jni-storage/layout/isolation/load.sh)
on CPU 2 records load, ticks and process counts about every two seconds.
Exclude the whole attempt if any sample sees a compiler, Cargo or more
than one JVM, or CPU 0 (CPU 4's sibling) is below 80% idle between the
first and last samples. Keep every attempt and repeat until the first
qualifying one. Sampling may miss brief interference. Resuming skips
completed attempts and rejects incomplete ones.

The [standard runner](../../../../../../../../../bench-jni-storage/measure.py)
pins each JVM to CPU 4 with G1, 256 MiB fixed heap, two active processors
and `-Xbatch`. Two checked JVMs precede 128 fresh unchecked JVMs per
attempt. Two series each alternate ABBA and BAAB for 16 rounds, starting
ABBA then BAAB respectively. The [load audit](../hint/loads.py) orders
HotSpot logs by distinct modification times, resolves each actual library
path, checks it against the schedule and records the file hash. Verify
the manifest before timing and after each attempt.

Each JVM alternates null and `hello, payload` first over ten warmup and
nine measured passes. Mixed runs measure 16,000 each of take, get and
retained item callback, then 1,000 each of slice write, vector read
and retained batch callback on 16 rows per label. In isolation, seed
two stores once before warmup with ID 42. Each batch accumulates
`storageGet(s, onError)!!.id` 16,000 times. Check the stored row before
and after timing, the original seed, the batch sum and the final sink
of 25,536,000 including warmups. No timed writes or callbacks occur
in isolation.

## Replay fresh results

Keep the released archive intact by copying the new files to an unused
sibling directory.

```sh
fresh="$base/fresh-get"
mkdir "$fresh" "$fresh/results" "$fresh/get"
cp "$here/"{reads.py,test_reads.py,Get.kt} "$fresh/"
cp "$out/"{pins,entries.txt,checks.txt,layout.csv,sha256.txt} "$fresh/"
cp "$out/get/checks.txt" "$fresh/get/"
for run in "$out"/[AB]-*-*; do
    dest="$fresh/results/${run##*/}"
    mkdir "$dest"
    cp "$run"/*.csv "$dest/"
done
python3 -B "$fresh/reads.py" > "$fresh/tables.md"
(cd "$fresh" && python3 -B -m unittest -q test_reads)
```

Apply the [paired estimator](../../../../../../../../../bench-jni-storage/README.md#protocol-fixed-before-timing)
separately to batches 1–9 and 3–9. Use each JVM's median ns per call,
average the two adjacent log ratios (hint / control) per round, then
transform the median and sorted ranks 4 and 13 of the 16 scores back
to percentages. AB and BA split pair medians by launch order. Repeat
columns show the median and maximum absolute percentage difference
between same-build launches within a round. A direction requires both
order medians and the entire interval on the same side of zero in each
series and window. The windows overlap. No outliers are removed and
the intervals apply per case.

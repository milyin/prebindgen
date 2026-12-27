# Borrowed JNI record writes with and without other storage calls

[Issue 1153](https://github.com/milyin/prebindgen/issues/1153) · [Full comparisons](tables.md)

**The candidate removed the repeatable release slowdown in isolation.
All twelve mixed cases still beat 0.5.1 in both windows.** For isolated
unlabelled writes, the first series' interval crossed zero and its BA
median was +0.28%. Neither late interval excluded zero. These results
leave small differences unresolved.

Paired changes in time per public call against 0.5.1, series 1 / 2.
Negative values mean the candidate took less time.

| Case | Batches 1–9 | Batches 3–9 | Result |
| --- | ---: | ---: | --- |
| Isolated unlabelled write | −0.47% / −0.77% | −0.13% / −0.71% | unresolved |
| Isolated text write | −24.82% / −25.09% | −24.95% / −24.66% | gain |
| Mixed unlabelled write | −8.26% / −7.90% | −6.10% / −6.31% | gain |
| Mixed text write | −45.19% / −45.72% | −45.33% / −45.63% | gain |
| Mixed text vector read | −65.19% / −65.23% | −65.36% / −65.08% | gain |

### Against unchanged develop

Isolated unlabelled writes dropped from 667–668 ns to 352–357 ns
(−47.16% / −47.01%). With text, time fell by 16.03% / 16.56%.
The gains held for batches 3–9 (−46.91% / −46.43% and −15.81% / −16.49%).

**The tradeoff was a slower mixed unlabelled write against develop.**
It took 2.29% / 2.13% more time, with 27 of 32 rounds slower. For
batches 3–9 the losses were 3.15% / 3.56%, with all 32 rounds slower.
The spare lookup and clearing still run when no new pages are needed.
The comparison combines those costs with the snapshot and other changes
in JVM execution. It does not isolate a cost for each step.

Mixed text writes gained 5.66% / 4.89% and retained text batch delivery
gained 3.82% / 3.98%. The other nine mixed cases were unresolved in both
windows. In particular, text vector reads changed by −0.92% / −0.04%
(−0.96% / −0.09% late). In both windows the second interval crossed zero.

## Why the callers disagree

On the same jars and native libraries, develop took **85.24% and 84.28%
longer** than 0.5.1 to replace 16 unlabelled rows in isolation. In the
mixed caller it took **10.35% and 11.22% less time**. Text writes gained
in both workloads. The conclusions held for batches 3–9.

The difference follows JVM heap allocation and first access to pages.
In a [separate diagnostic](diagnostics.csv), we changed one JVM flag
while keeping each caller and its inputs intact. With
`-XX:+AlwaysPreTouch`, HotSpot touches heap pages before the workload
starts. These are medians across three diagnostic JVMs per cell, in
ns per unlabelled write. Both configurations logged GC events.

| Build | Slice only | Slice only, pre-touched | Mixed | Mixed, pre-touched |
| --- | ---: | ---: | ---: | ---: |
| 0.5.1 | 353 | 354 | 336 | 339 |
| Develop | 657 | 322 | 302 | 293 |

The two isolated develop launches in each trial both had two young
collections. Pre-touch moved page faults to startup and increased the
**whole process** fault count. To separate that cost from the calls, a
[second diagnostic](allocation.sh) replaced the clock reads in a copy
of the caller with thread allocation and process minor fault counters.
These [batch totals](allocation.csv) include one JVM per combination.
Allocation is the median divided by 1,000 calls. Fault counts are medians
per 1,000 calls with the ordinary heap policy.

| Build | Label | Java bytes per call | Isolated faults | Mixed faults |
| --- | --- | ---: | ---: | ---: |
| 0.5.1 | null | 0 | 8 | 7 |
| Develop | null | 984 | 248 | 0 |
| Candidate | null | 96 | 31 | 0 |
| 0.5.1 | text | 0 | 8 | 8 |
| Develop | text | 6,976 | 1,714 | 0 |
| Candidate | text | 4,448 | 1,095 | 0 |

All six isolated medians fell to zero faults with pre-touch.
For develop, 984,000 bytes occupy about 240 pages of 4 KiB each. The mixed JVM
does other allocation-heavy work before these calls, and can reuse
pages it has already touched. The allocation counter excludes native
allocations, including the old vector and the required storage clone.
Reading process statistics adds overhead and includes other threads.
This evidence explains most of the gap on this host. It cannot assign
every nanosecond to faults, exclude compilation effects, or predict
long-running services or other collectors. No diagnostic options or
instrumented callers enter the [comparison tables](tables.md).

## Change and limits

A top-level borrowed packed slice of direct scalar and optional text
fields now takes one typed array snapshot. The same field writer walks
that snapshot, including its second pass when text is present. One
writer per thread and generated runtime can be kept for reuse, bounded
to the native input frame's 1,024-byte budget. A checkout clears the
slot before packing. Sibling arguments and reentrant calls therefore
have independent storage. Each successful checkout starts a `try` block
that covers packing, later arguments, validation, the locked call and
result delivery. Cleanup runs in reverse order. It clears the used bytes
including padding, and discards writers that grew past the limit.

The JVM still allocates a snapshot and encodes present strings. Large
frames still grow, and reentry can allocate another frame. Owned lists,
required strings, handles and custom conversions keep their existing
paths by default. Rust bindings match develop byte for byte. The JNI
copy, validation, borrowed row lifetimes, C layout and storage clone
are unchanged. No caller or workload changes were used to recover time.

## Reproduction

| Directory | Source |
| --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef) |
| B | [Unchanged develop](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938) |
| D | [Candidate](https://github.com/milyin/prebindgen/tree/d34906ab254f0ff87c581795f3a194043dc43c8a) |
| Harness | [Isolated and mixed callers](https://github.com/milyin/prebindgen/tree/526c2b3575886aeef83a4f2635da8a207f9c4527/examples/bench-jni-storage) |

The host used Linux 7.0.0-56-generic x86-64 on an i7-7700K, Rust and
Cargo 1.93.0, Kotlin/JVM 2.1.0, Temurin 17.0.21.1+2 and Python 3.14.9.
Run from the repository root with these commits and cached dependencies.
Use a fresh destination. The [build script](prepare.sh) uses git archives,
the A and B lock snapshots, incremental compilation off and
`cargo build --locked --offline --release -p perftest-kotlin`. Both newer
builds use the B lock. It checks generated outputs and compiles one jar
per build with all four modes. [SHA-256 hashes](sha256.txt) identify
the files used here. Native hashes can vary with build directories.

```bash
bench=examples/bench-jni-storage
here=$bench/slice/isolated
out=target/borrowed-rows
bash "$here/prepare.sh" "$out"
bash "$here/measure.sh" "$out"
# Separate diagnostics
PYTHONPATH="$bench" python3 -B "$here/diagnose.py" "$out" A B
bash "$here/allocation.sh" "$out"
```

[Measurements](measure.sh) follow the [fixed protocol](../../README.md#protocol-fixed-before-timing).
We completed the control before building D, then used
`--candidate-only` for the two remaining pairs. Each comparison uses
two series of 16 alternating ABBA/BAAB rounds, 128 fresh JVMs, CPU 4,
256 MiB fixed heap, G1, two active processors and synchronous compilation.
Each JVM runs ten warmup passes then nine measured batches. The same
artifacts serve both workloads and both comparisons for each build.
The CSV columns A and B denote the first and second build in each
comparison, with positive changes meaning slower. The [tables](tables.md)
link each raw CSV. They preserve all samples and use the paired sign
interval and order rule separately for each window. The windows overlap.
The three runs contain 48,384 measured batch totals. The [control](control-load.csv),
[release](release-load.csv) and [direct](direct-load.csv) load logs sampled
every two seconds on CPU 2. All 344 samples saw at most one JVM and
no compiler. This sampling cannot exclude short interruptions.
An unresolved direction does not establish equivalence.

```bash
bash "$here/tables.sh" | diff -u "$here/tables.md" -
for pair in control release direct; do
    for window in '' --late; do
        python3 -B "$bench/summarize.py" $window --pairs --slice-only "$here/$pair-slice.csv"
        python3 -B "$bench/summarize.py" $window --pairs "$here/$pair-mixed.csv"
    done
done
```

## Correctness checks

```bash
cargo test --offline -p prebindgen-jni
python3 examples/record-generated.py --check
SANITIZE=1 python3 examples/check.py
```

All 361 unit tests, 6 integration tests and 23 doc tests passed, including
the two-argument test for reverse release order and the controls for
owned inputs and required text. All 521 generated files matched.
The sanitizer run passed with a C compiler wrapper routing the two C
smoke programs' `tmpfile()` calls to unlinked temporary files in
`TMPDIR`. This kept the abort assertions, sanitizer flags and child
stderr checks intact. The JVM clients ran under checked JNI.

The [release smoke test](../../integrated/check.sh) also passed. The
[shipped client](../../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
checks 5,000 rows from a single-read list, mixed labels with NUL and
supplementary Unicode, order, reuse, replacement, clearing, late invalid
UTF-16, malformed frames, callback exceptions and closure. The new
checks reenter from a throwing error handler, check that two live
writers have different backing arrays, and verify clearing, reuse and
discard after growth. The common benchmark checks each build under
`-Xcheck:jni` before each timing run.


## Owned controls

[Raw totals](owned.csv) · [Build hashes, ranges and samples](directions.json)

The separate [directional caller](../../../bench-callbacks/CallbackBench.kt)
ran six rotating rounds of three fresh JVMs on CPU 4, with fixed 256 MiB
heap, ten warmup passes and nine batches of 5,000 calls each. Values below
are medians of JVM medians in ns per 16-row call for batches 1–9 / 3–9.
This is a supplementary check with the callback harness's own launch
settings and schedule. The storage sign rule does not apply here.

| Operation | 0.5.1 | Develop | Candidate |
| --- | ---: | ---: | ---: |
| Owned input, null | 301.40 / 299.29 | 268.75 / 265.96 | 267.21 / 266.17 |
| Owned input, text | 6015.74 / 5998.63 | 1897.67 / 1885.67 | 1899.75 / 1889.18 |
| Output, null | 2808.56 / 2795.65 | 707.84 / 702.88 | 701.04 / 691.61 |
| Output, text | 5889.68 / 5902.26 | 1814.20 / 1805.91 | 1813.67 / 1800.36 |

Both candidate input medians were within 0.6% of develop in both windows.
Only `BulkRuntime.kt` differed in the two generated fixture trees.
[CheckInput.kt](../../../bench-callbacks/CheckInput.kt) passed under
checked JNI, including the single-read list, invalid text and retry.

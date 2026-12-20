# Borrowing 64 Longs through generated JNI calls

[Issue 1095](https://github.com/milyin/prebindgen/issues/1095) compares
[0.5.1 (A)](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
with [develop (B)](https://github.com/milyin/prebindgen/tree/e4f6d5f15863bfb7afd783a1aa34ee5dc3b572cf).
The [protocol](protocol.md) and runner were committed at
`124d1c6746d8cd4a00c5be26d0ee9e5488bab983` before timing.

**The flat comparison is inconclusive.** Develop took less time in
20 of 24 paired rounds, with a median change of −4.255%. Both launch
orders favored develop, but the interval sits inside the identical-build
repeat band (−29.24% to +41.32%). This run establishes neither a
regression nor equivalence against the direct control.

**Develop was faster than the original whole-object path** in all 24
rounds. Its entire interval cleared even the larger repeat band
(−36.74% to +58.08%). This comparison changes the transport as well
as the generator revision.

| Control | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| flat | 81.142 | 79.335 | -4.255 [-6.722, -2.622] | -4.947 | -3.340 | +41.316 | +25.550 | inconclusive |
| object | 101324.053 | 78.326 | -99.923 [-99.929, -99.919] | -99.921 | -99.923 | +22.558 | +58.081 | faster |

A and B times are medians of 48 JVM medians per row. Change uses
[paired differences](paired.txt) within rounds. Negative means less time
on B. AB and BA are median changes by launch order. Repeat columns
express the 90th percentile magnitude of within-build log changes as
an upward percentage. The sign interval uses ranks 6 and 19 of 24
rounds (nominal 99.34% coverage under the protocol assumptions).

All 192 fresh JVMs completed 20 warmup and 9 measured batches. Across
1,728 measured batches the validated totals **per build** were
43,200,000 calls and a sum of 2,764,800,000 for the flat comparison,
and 1,296,000 calls and a sum of 82,944,000 for the object comparison.
The controller also verified all 3,840 warmup sinks.

### Limits

The shorter batches in the object comparison exposed a first-batch
spike on B. Across its 48 JVMs the median first measured batch cost
11,132 ns/call. Positions 2–9 had medians of 77–81 ns/call. A's first
position cost 119,887 ns/call and later positions 100,695–106,803.
All nine positions contribute to each JVM median. The result describes
typical batches and should not be used to predict total elapsed time.
The cause of the spike was not instrumented.

This is one pinned logical CPU on a Ryzen 7 5800H under WSL2. Host
load, compilation and scheduling can affect consecutive JVMs and
violate the independence assumption. Repeat noise covers this run
only. The shared all-ones input also limits generalization to trees
with separately allocated children.

## What the timer covers

[flat.rs](flat.rs) extracts the two roots, common binary tree and
borrowed Rust sums from the [original fixture](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-flat/src/ext.rs#L1166-L1291).
Each timed call reads 64 signed 64-bit leaves, adds them in Rust and
accumulates the returned Long in Kotlin. As in the
[original caller](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/Bench.kt#L123-L130),
the all-ones input shares each subtree between the left and right branches.
[Bench.kt](Bench.kt) constructs it once before warmup. Its inline loop
uses the generated public API with the same throwing error handler on
[A](A.kt) and [B](B.kt). The timer excludes construction, sink validation
and printing. All three native methods return a primitive Long.

| Build and public call | Compiled native method on bench.JNINative | JVM slots |
| --- | --- | ---: |
| [A](A.rs) `largeFlatInputSum` | instance `largeFlatInputSum` with 64 Longs and Object | 130 |
| A `largeObjectInputSum` | instance `largeObjectInputSum` with ObjectBoundary64Object and Object | 3 |
| [B](B.rs) `largeFlatInputSum` | static `call_large_flat_input_sum_5af139ce4013c7d2` with 64 Longs and Return_Empty_ErrorEmpty_a7ee757e32992e01 | 129 |

Each Long costs two slots. A also counts the receiver. Both A wrappers
acquire a thread-local error capture for the final Object parameter.
See [artifacts.json](artifacts.json) for full `javap -p -s` descriptors.
Inspect `bindings.rs` and `kotlin/` in each build's
`target/release/build/callback-bench-*/out/` for the generated code.

* **A flat** reads the 64 leaves in Kotlin. Rust converts the jlongs,
  reconstructs the tree from the leaves up and borrows the root.
* **A whole object** opts the twin root into `.jobject_input()`.
  Rust recursively calls JNI `get_field` for the child references and
  Long values (126 child edges and 64 values), then borrows the decoded
  tree. Sharing subtrees does not skip any branches.
* **B** uses `expand_param!(&ObjectBoundary64).reconstruct()`. Kotlin
  extracts the same 64 leaves with per-argument exception handling and
  releases the return capture in `finally`. Rust rebuilds an owned
  temporary inside `boundary` and borrows it with `as_ref()` for the sum.
  Both comparisons use this one generated route.

These are generated source operations. The timing includes the wrapper,
JNI transition, reconstruction, sum and sink addition. It cannot isolate
their individual costs or establish which temporaries survive optimization.

## Correctness and replay

Each path passed a separate `-Xcheck:jni` JVM using the timed release
artifacts. Reusing the same two roots twice gave **64** for ones and
**274877908960** for 64 distinct leaves with alternating high words
5 and −3 plus the zero-based leaf index. Each of 64 single-leaf probes
returned 1. This catches omitted or duplicated leaves. A commutative
sum cannot detect pure permutations.

[artifacts.json](artifacts.json) records revisions, environment, checked
output and SHA-256 identities for the inputs, generated sources, JARs
and libraries. The runner verifies the shared lock snapshots and checks
the artifact hashes again after timing. [samples.csv](samples.csv) has
one row per fresh JVM. Count and sink apply to **each** batch. Warmup
and measured columns hold elapsed nanoseconds in order. The last column
is the median of the nine measured times divided by count.

From the repository root, validate the archive and compare each round's
two paired differences and combined change against the saved percentages.
Python 3 replay prints the results directly if you omit the pipe to diff.

```sh
d=examples/bench-borrowed-input
python3 -B "$d/compare.py" | diff -u "$d/paired.txt" -
```

For a fresh comparison use Linux x86-64, Rust 1.93.0, Kotlin 2.1.0,
Temurin 17.0.21.1+2 and an offline Cargo cache populated for the
[shared lock snapshots](../bench-gc-handles/comparison). Put java,
javap and kotlinc on PATH. Use a fresh directory and leave other builds
idle while collecting.

```sh
d=examples/bench-borrowed-input
o=target/inputs
mkdir -p "$o"
git worktree add --detach "$o/A-src" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$o/B-src" e4f6d5f15863bfb7afd783a1aa34ee5dc3b572cf
JAVA_OPTS="-Xms128m -Xmx1g" CARGO_INCREMENTAL=0 python3 -B "$d/compare.py" --collect "$o"
```

[compare.py](compare.py) combines the common Kotlin caller with the
build-specific entry point. The [fixture builder](../bench-callbacks/prepare.py)
runs `cargo build --offline --release` with default settings and
`kotlinc -include-runtime`. Build location can affect hashes. All JVMs
use `-Xms256m -Xmx256m -XX:+UseG1GC -Xbatch`. Only the correctness
processes enable checked JNI.

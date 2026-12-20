# JNI token costs against 0.5.1

[Issue 1087](https://github.com/milyin/prebindgen/issues/1087) compares
[0.5.1 (A)](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
with [develop (B)](https://github.com/milyin/prebindgen/tree/1fc74d2704b5484827ec374aa873a9e89698f53f).
The [protocol](protocol.md) and runner were committed at
`39c49efac66a63f0924cbad2723e9795b5a931de` before timing.

**All four operations took longer on develop in this run.** Plain
creation plus explicit close had the largest change, about 20 ns more
per lifecycle. Managed creation plus close had the smallest relative
change. Even its lower interval endpoint (+5.42%) exceeded the larger
same-build repeat threshold (+3.82%).

| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| plain-read | 10.254 | 12.697 | +23.982 [+22.034, +25.115] | +24.057 | +23.865 | +3.724 | +11.494 | slower |
| managed-read | 10.128 | 12.783 | +26.794 [+25.091, +29.147] | +27.247 | +25.672 | +4.475 | +8.798 | slower |
| plain-close | 18.425 | 38.019 | +106.619 [+102.886, +112.268] | +106.361 | +105.148 | +4.420 | +23.909 | slower |
| managed-close | 120.464 | 128.388 | +6.725 [+5.418, +7.351] | +6.932 | +6.697 | +3.219 | +3.817 | slower |

A and B times are medians of 48 JVM medians each. Changes use the
24 paired rounds. Positive values mean more time on B. In every case,
all 24 combined round scores were positive. AB and BA show median
changes by launch order. Repeat columns show the 90th percentile
magnitude of same-build variation, expressed as an upward percentage.
For each case, ranks 6 and 19 of the sorted round scores give a sign
interval with nominal coverage 99.34% under the protocol assumptions.
This accounts for testing four cases at a family error budget of 5%.

All 96 JVMs completed 10 warmup and 9 measured passes. Across the
3,456 measured batches, **each build per ownership mode** completed
108,000,000 reads (sum 756,000,000) and 21,600,000 create-close pairs
(completion count 21,600,000). The caller also checked each warmup sum
and completion count. The latter counts successful loop iterations.
Exact destruction is checked separately.

### Limits

The first measured managed-read batch was consistently expensive despite
warmup. Its median across JVMs was 123.29 ns/op on A and 109.23 on B.
The next eight batch positions had medians of 10.04–10.18 and 12.70–12.86
respectively. All nine contribute to each JVM median as planned. The
result describes typical batches and cannot predict startup or total
elapsed time. The cause of the spike was not instrumented.

This is one pinned logical CPU on a Ryzen 7 5800H under WSL2. Host
scheduling, JVM compilation and collection may affect adjacent rounds.
Identical repeats cover process variation within this run only. The
comparison measures the full generated path and cannot assign the loss
to any one step. Diagnosis, changes and matched remeasurement belong
in separate work.

## What crosses the boundary

[flat.rs](flat.rs) copies the two one-field tokens and functions from the
[original example](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-flat/src/lib.rs#L308-L338).
Both have a single i64, the default trivial destructor and one native box.
The [registration](bindings.rs) uses the same constructors and methods on
both sides. Only the import of `fun!` changes from `prebindgen_registry` to
`prebindgen_jni`. The [caller](Bench.kt) supplies the same throwing error
handler and uses the public API throughout.

* Live reads reuse two owners outside the timer. `plain.tokenValue(onError)`
  and `managed.tokenGcValue(onError)` each return 7 to a Long sum.
* One lifecycle is `Token.tokenNew(1L, onError).close()` or
  `TokenGc.tokenGcNew(1L, onError).close()`. Count completed iterations.
  This includes two JNI calls, allocation, wrapper construction, synchronous
  release and, for managed owners, Cleaner registration and cancellation.
  Neither abandoned owners nor asynchronous Cleaner latency are measured.

Inspect `target/release/build/callback-bench-*/out/` under each build.
Both contain `bindings.rs` and generated Kotlin. The [shared builder](../../bench-callbacks/prepare.py)
uses the library name `callback_bench` for both.

| Path | A, `kotlin/bench.kt` | B, `kotlin/bench/*.kt` |
| --- | --- | --- |
| Read | Check isClosed, acquire thread-local JniErrorHandlerCapture, synchronize with withSortedHandleLocks, read ptr (atomic cell for TokenGc), invoke JNINative.tokenValue or tokenGcValue. Rust checks zero/tag and borrows through OwnedObject. | Token or TokenGc delegates to a private helper. Acquire a thread-local return capture, lock with withHandleLocks or withGcHandleLocks, pass raw to JNINative.call_token_value or call_token_gc_value (hash suffix omitted). Rust validates alignment and non-null inside boundary, then borrows Allocation.value. The managed path fences reachability. Release the capture in finally. |
| Create | JNINative.tokenNew or tokenGcNew returns a boxed address. Construct the wrapper, registering the managed cell with the Cleaner. | JNINative.call_token_new or call_token_gc_new returns the address of a boxed Allocation. Wrap with rollback on failure. Managed wrappers register a separate Release state. |
| Close | Under the monitor, tag ptr or claim the cell via releaseCell CAS. Call freePtr to drop the box, then clean the managed registration. | NativeHandle.close synchronizes and tags raw. Managed markConsumed also disarms Release via getAndSet and cleans the registration. freeNative invokes a typed JNINative.drop entry and Rust drop_pointer. |

## Validation and replay

[artifacts.json](artifacts.json) contains tool versions, SHA-256 identities
for the fixture, locks, generated sources, JARs and native libraries, and
the checked-JNI output. Each build first appends [drop.rs](drop.rs) to
the Rust fixture. The checker requires exactly one drop per owner, with
the expected signed 64-bit value before the first close returns. It checks
live values twice, the managed survivor, repeated close and four stale
reads reaching the handler. It repeats in a fresh checked JVM after
rebuilding without tracing. Only that second artifact pair is timed.
The controller rechecks both artifact hashes after timing.

From the repository root, replay the [raw batches](samples.csv) with Python 3.
Each row holds one JVM's nine elapsed times in ns for one case, the common
count and sink **per batch**, and the reconstructed median ns/op. The last
three columns of each detailed round line are changes in AB order, BA order
and their combined log score converted to percent.

```sh
d=examples/bench-gc-handles/comparison
python3 -B "$d/analyze.py" --rounds
```

For a new run use Linux x86-64, Rust 1.93.0, Kotlin 2.1.0, Temurin
17.0.21.1+2 and an offline Cargo cache populated for both lock snapshots.
Put java and kotlinc on PATH. Use a fresh output directory and keep
other builds idle during timing.

```sh
d=examples/bench-gc-handles/comparison
o=target/handles
mkdir -p "$o"
git worktree add --detach "$o/A-src" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$o/B-src" 1fc74d2704b5484827ec374aa873a9e89698f53f
JAVA_OPTS="-Xms128m -Xmx1g" CARGO_INCREMENTAL=0 python3 -B "$d/run.py" "$o"
python3 -B "$d/analyze.py" --rounds "$o/samples.csv"
```

The runner uses `cargo build --offline --release` with default release
settings, checks the lock snapshots, then compiles generated Kotlin and
Bench.kt with `kotlinc -include-runtime`. Every JVM uses
`-Xms256m -Xmx256m -XX:+UseG1GC -Xbatch`. Only the four validation JVMs
add `-Xcheck:jni`. New artifact hashes may vary with build location.

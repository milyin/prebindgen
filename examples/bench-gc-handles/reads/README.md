# JNI reads of a live plain or managed owner

[Task 1091](https://github.com/milyin/prebindgen/issues/1091) follows
[the original comparison](../comparison/README.md) and
[the creation and close change](../lifecycle/README.md).
[Commands and checks](replay.md) reproduce the measurements.

Relative to 0.5.1, plain reads moved from +12.3% to −29.9% and managed reads from +16.5% to −26.7%. Both improvements cleared the repeat thresholds. Managed creation plus close took 6.6% less time. Plain creation plus close measured +2.8% with a +1.2% to +3.7% interval inside the 5.7% repeat band. A small loss remains possible and parity is unproven.

## What changed

Both paths read a signed 64-bit field from the same live owner 250,000
times per batch. Only the two separate lifecycle controls construct and
immediately close wrappers inside their timers. The Kotlin caller and
Rust token definitions are unchanged.

The old read wrapper reserved a mutable thread-local return capture before
taking the monitor. Its fast path looked up the first frame, checked and
set its status, passed it to JNI, checked for failure after unlocking,
then released the frame in `finally`. Native success already returns the
scalar directly. No success data flows through the frame.

The [generator](../../../prebindgen-jni/src/lib.rs) now passes a
[stateless Kotlin companion](../../../prebindgen-jni/src/native_handle.kt)
for a single shared handle wire with a direct scalar result, no domain
error, no sequence callback and no output cleanup. Here is the generated
difference with argument validation and hashed names shortened.

```diff
-val returnCapture = bench.Return_Empty_ErrorEmpty_a7ee757e32992e01.acquire()
-try {
-    val nativeResult = try {
-        bench.withHandleLocks(h) { bench.JNINative.call_token_value(h?.raw ?: 0L, returnCapture) }
-    } catch (failure: bench.HandleValidationFailure) { return@run onError.run(failure.message) }
-    if (returnCapture.status == 2) return@run onError.run(returnCapture.message)
-    nativeResult
-} finally { returnCapture.release() }
+val nativeResult = try {
+    bench.withHandleLocks(h) { bench.JNINative.call_token_value(h?.raw ?: 0L, bench.HandleValidationFailure) }
+} catch (failure: bench.HandleValidationFailure) { return@run onError.run(failure.message) }
+nativeResult
```

The [managed helper](../../../prebindgen-jni/src/gc_native_handle.kt)
still uses `withGcHandleLocks` with a reachability fence in `finally`.
The monitor covers both the raw pointer load and native borrow. Close
and take still use that same monitor. The wrapper invokes user code
after unlocking. A stale call now pays for an internal exception on the
failure path. The [native reporter](../../../prebindgen-jni-runtime/src/return_callback.rs)
invokes the same `bindingError(String, boolean)` descriptor and preserves
pending exceptions. The new receiver throws a fresh `HandleValidationFailure`
into the existing catch. Nested and concurrent calls share no error state.
The success-transfer bit has no cleanup work for this shape. Owned
results, consuming calls and domain errors keep their previous delivery.

### Isolating the cost

Changing only the Kotlin capture path with the same untraced develop
library and caller gave these four fresh JVM medians in ns/op.
[All diagnostic batches](probe.csv) use case numbers 0–3 in column
order below. These exploratory runs isolate the change. They do not
supply the intervals used for acceptance.

| JAR | Plain read | Managed read | Plain pair | Managed pair |
| --- | ---: | ---: | ---: | ---: |
| Develop | 10.562 | 10.948 | 17.049 | 106.248 |
| Probe | 6.563 | 6.944 | 17.375 | 102.055 |
| Probe | 6.413 | 6.833 | 17.442 | 107.566 |
| Develop | 10.720 | 11.323 | 17.495 | 104.491 |

In separate compilation logs, the final HotSpot on-stack replacement
of `BenchKt.main` at bytecode index 336 reported only one eliminated
monitor in each build, the plain close at index 418. Both logs showed
blocking level 3 and 4 compilations at 336 between the first measured
plain and managed read printouts. This is consistent with a compilation
spike. Logging affects timing and cannot assign all of the spike to JIT work.

The generated Rust hash is identical before and after. On this x86-64
fixture both reads share a native implementation. It checks zero and
the three low alignment bits before loading the value. The 0.5.1
entries check zero and the tag bit. The fuller check stays inside the
panic boundary. The probe recovers the loss with those instructions
unchanged. It does not separate individual capture operations or estimate
the cost of locking under contention.

## Matched release comparisons

A is 0.5.1 `5e149f869710dfb71162c5af854c20e3ccb44cef` in both runs.
Each used the [fixed protocol](../comparison/protocol.md) on logical CPU 0
of a Ryzen 7 5800H under WSL2. Each of 24 rounds launched four JVMs in
ABBA or BAAB order, alternating by round. Each JVM used
`-Xms256m -Xmx256m -XX:+UseG1GC -Xbatch`, ten warmup passes and all nine
measured passes with alternating case order.

The ns/op columns show medians of 48 JVM medians each. Positive changes
mean B took longer. Each round averages two adjacent log(B/A) ratios.
The median and ranks 6 and 19 give the estimate and sign interval in
percent, with nominal 99.34% coverage per case. Repeat columns show the
90th percentile magnitude of within-round identical-build log ratios as
upward percentages. A direction requires agreement by pair order and an
interval entirely beyond the larger repeat band in log space.

### Before

B is develop `3b2dd1d5a80f68da964d53b4cf2a5e718061798b`, including
the earlier lifecycle change. [Raw samples](before/samples.csv) and
[hashes, tool versions and checked JNI](before/artifacts.json).

| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| plain-read | 9.413 | 10.565 | +12.315 [+10.790, +12.961] | +12.416 | +11.353 | +5.850 | +6.959 | slower |
| managed-read | 9.395 | 10.978 | +16.466 [+14.684, +17.969] | +16.668 | +15.938 | +10.489 | +12.766 | slower |
| plain-close | 17.138 | 17.442 | +1.657 [-1.004, +3.857] | +2.135 | +1.124 | +12.317 | +8.489 | inconclusive |
| managed-close | 111.452 | 104.779 | -5.605 [-7.073, -4.760] | -5.772 | -6.485 | +5.875 | +7.955 | inconclusive |

### After

B is candidate `a7ff2d4885bf9cb723ad5aba06d86d947a3b0fa3`.
[Raw samples](after/samples.csv) and
[hashes, tool versions and checked JNI](after/artifacts.json).

| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| plain-read | 9.444 | 6.617 | -29.904 [-30.802, -29.255] | -30.088 | -30.255 | +4.154 | +3.024 | faster |
| managed-read | 9.464 | 6.960 | -26.715 [-27.387, -25.817] | -26.510 | -26.841 | +4.104 | +3.016 | faster |
| plain-close | 17.233 | 17.657 | +2.822 [+1.205, +3.692] | +2.815 | +2.451 | +5.065 | +5.662 | inconclusive |
| managed-close | 112.317 | 104.420 | -6.576 [-7.850, -5.586] | -6.817 | -6.864 | +4.263 | +3.815 | faster |

Each comparison validated 96 JVMs and 3,456 measured batches. Per build
and ownership mode in each comparison, 108,000,000 measured reads summed
to 756,000,000. The separate lifecycle rows counted 21,600,000 completed
pairs each. Warmup checks also passed. The paired comparisons are against
0.5.1 independently. Host drift can affect the two runs and violate the
assumption of independent rounds with a common median.

### Startup and typical cost

The first measured managed batch was slow on all four sets of JVMs.
These are medians across the 48 processes at each batch position, in
ns/read. The range covers the next eight position medians.

| Run | Build | First | Next eight |
| --- | --- | ---: | ---: |
| Before | 0.5.1 | 113.200 | 9.330–9.430 |
| Before | Develop | 95.938 | 10.888–11.030 |
| After | 0.5.1 | 114.065 | 9.354–9.497 |
| After | Candidate | 102.061 | 6.892–6.989 |

Every position enters the planned JVM median. The candidate's plain
positions ranged from 6.410 to 6.698 ns/read. These results describe
typical batches on this host. They cannot establish startup performance
or total elapsed cost. The lifecycle controls do not isolate the effect
of this patch from changes already on develop.

## Correctness

Focused JNI and runtime tests passed. Workspace tests passed 802 with
one ignored header test that ran separately in the sanitized suite.
All 484 generated files matched. Formatting, Clippy with warnings denied,
the sanitized examples, standalone checked lifecycle and the scalar echo
and owned callback checks passed. Both bulk projections matched their
snapshots and passed four checked JVMs.


The [lifecycle test](../../covertest-kotlin/kotlin/io/prebindgen/covertest/GcHandles.kt)
races single-owner reads against transfer and close in both modes. It checks
nested stale reads, unlocked error delivery, throwable identity, successful
reuse of the transferred owner and one native drop. Scheduling can vary
which side wins each race. The external driver's checked runs cover
−4,294,967,297 and +4,294,967,297, four stale calls, repeated close and
a still-live managed sibling. Tracing checks a single synchronous drop
per owner. Separate untraced checked JVMs verify the actual timing artifacts.

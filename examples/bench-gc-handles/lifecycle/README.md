# JNI ownership costs after changing the direct return path

[Task 1090](https://github.com/milyin/prebindgen/issues/1090) measures
`Token.tokenNew(1L, onError).close()` and its Cleaner-managed twin.
[Commands and checks](replay.md) use the
[external driver](https://github.com/milyin/prebindgen/tree/007b0c19556c2b8ecfe8393f781891bea472b592/examples/bench-gc-handles/comparison)
without merging it.

**The plain pair moved from +101.66% to −0.11% against 0.5.1.**
The new interval spans −1.14% to +2.35%, within the 9.55% repeat
threshold. The managed pair moved from +5.06% to −5.50%. Its interval
overlaps the 6.32% repeat threshold. Both final results are inconclusive.
Parity and a managed speedup remain unproven. The two read controls
remain slower than 0.5.1 and are tracked in
[1091](https://github.com/milyin/prebindgen/issues/1091).

## Matched release results

Both runs compare against 0.5.1 `5e149f869710dfb71162c5af854c20e3ccb44cef`
(A). Each has 24 paired rounds and 96 fresh JVMs on logical CPU 0 of a
Ryzen 7 5800H under WSL2. The
[predeclared protocol](https://github.com/milyin/prebindgen/blob/007b0c19556c2b8ecfe8393f781891bea472b592/examples/bench-gc-handles/comparison/protocol.md)
uses 10 warmup passes, then all nine batches per case per JVM, with forward
and reverse case order. Each odd round runs ABBA, each even round BAAB.
The flags are `-Xms256m -Xmx256m -XX:+UseG1GC -Xbatch`.

The individual times are medians of 48 JVM medians per build. Positive
changes mean B took longer. The effect is the median across rounds of
the mean of the two log ratios in each round, converted to percent.
The sign interval uses ranks 6 and 19 (nominal 99.34% coverage per case).
The repeat columns are the 90th percentiles of absolute within-round log
ratios for identical artifacts, expressed as upward percentages. A direction
requires both order medians to agree and the entire interval to clear
the larger repeat threshold in log space.

### Before

B is develop `1fc74d2704b5484827ec374aa873a9e89698f53f`.
[Raw batches](before/samples.csv) and [hashes and checked runs](before/artifacts.json).

| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| plain-read | 10.086 | 12.073 | +19.706 [+18.833, +20.771] | +19.645 | +19.797 | +2.966 | +3.009 | slower |
| managed-read | 10.063 | 12.120 | +20.388 [+19.680, +21.972] | +20.256 | +20.161 | +4.963 | +2.080 | slower |
| plain-close | 18.402 | 37.098 | +101.662 [+98.223, +106.434] | +101.601 | +101.487 | +7.115 | +25.520 | slower |
| managed-close | 119.000 | 125.167 | +5.064 [+4.194, +6.783] | +5.171 | +5.719 | +2.501 | +5.688 | inconclusive |

### After

B is candidate `83ac039b8edd9efb6f704afa561e6c304345b604`.
[Raw batches](after/samples.csv) and [hashes and checked runs](after/artifacts.json).

| Case | A ns/op | B ns/op | Change % [interval] | AB % | BA % | A repeat % | B repeat % | B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| plain-read | 9.752 | 11.108 | +11.823 [+10.856, +13.118] | +12.235 | +11.478 | +5.234 | +5.953 | slower |
| managed-read | 9.738 | 11.565 | +17.456 [+16.462, +18.377] | +16.689 | +18.009 | +5.238 | +8.848 | slower |
| plain-close | 17.868 | 18.200 | -0.113 [-1.138, +2.352] | +0.684 | +1.496 | +9.545 | +7.037 | inconclusive |
| managed-close | 115.312 | 110.199 | -5.502 [-7.220, -4.747] | -6.197 | -5.553 | +6.146 | +6.318 | inconclusive |

Each replay validated 3,456 measured batches. Per run, per build and
per ownership mode, the totals are 108,000,000 reads (sum 756,000,000)
and 21,600,000 completed pairs. Completion is a loop count. Drop checks
use separate traced builds. No abandonment, checked JNI or destructor
logging runs inside either timing loop.

The plain pair’s marginal medians differ by +0.33 ns. Both order
medians are slightly positive. The paired median can have a different
sign because the protocol pairs adjacent JVMs before taking the median.
The two runs are independently paired against 0.5.1. Differences between
runs can include host drift. The sign intervals assume independent rounds
with a common median, which scheduling and compilation can disrupt.

Both read gaps were smaller in the second comparison, with no direct
paired test between develop and candidate. The first measured managed
read batch still spiked. Its median was 120.38 ns on A and 102.12 ns on
B in the second run, versus 9.67–9.83 and 11.38–11.66 ns across the
next eight positions. All nine enter each JVM median. The estimates
describe typical batches on this host and do not predict startup costs.

## Why the plain wrapper mattered

The generated JNI constructor returns one boxed address. Kotlin constructs
a wrapper under rollback protection, then the caller immediately closes it
under the wrapper monitor. The local validation catch previously evaluated
`return@run onError.run(failure.message)`. A handler can supply an
existing owner. HotSpot inlined the constructor helper and close on the
hot path, but retained the temporary Token allocation.

Direct handle returns now record `returnCapture.bindingError(failure.message, false)`
and use `0L` only as the ignored result on that failure path. The status
check routes the failure to the original handler before materialization.
The false flag means no native success to discard. This keeps the handler
result off the exception edge that prevented scalar replacement. See
[the generator](../../../prebindgen-jni/src/lib.rs) and a
[generated example](../../covertest-kotlin/generated/kotlin/io/prebindgen/covertest/gc/Functions.kt).
The constructor still drops the raw allocation if wrapping fails. Capture
release still runs in finally, including on nested handler calls and throws.

The [native reporter](../../../prebindgen-jni-runtime/src/return_callback.rs)
moves the repeated JNI failure path out of line, preserving pending
exceptions and the success-transfer bit. The
[typed drop](../../../prebindgen-jni-runtime/src/lib.rs) checks the same
non-null and alignment rules before reclaiming the Box. The borrowed
diagnostic avoids allocating an error String in the drop entry and the
destructor remains inside the panic boundary. On these x86-64 release
libraries the token constructor prologue shrank from six register pushes
plus 104 bytes of stack to three pushes plus 48 bytes. Typed drop went
from five pushes to one. Both test zero and all three low alignment bits.
The plain and managed constructors share a native entry in each library,
as do the two drop methods.

The [Cleaner action](../../../prebindgen-jni/src/gc_native_handle.kt)
now holds the atomic pointer in the action object itself. Disarm and run
still exchange it for zero. Explicit release cancels registration under
the monitor. Take and native consumption disarm the old owner. A registered
action never retains the wrapper. The public calls, synchronization,
reachability fences and destructor selection are unchanged.

## Separate diagnostic runs

[HotSpot compilation records and timings](probes/jit.csv) cover one
fresh JVM per combination using the same caller and untraced artifacts.
Cases 0–3 are plain read, managed read, plain pair and managed pair.
The generated native method declarations have identical hashes across
the two develop builds, allowing the two JARs to exchange libraries.
0.5.1 uses a different ABI and runs only with its own library.

| JAR | Native | Token allocation eliminated | Plain ns/pair | Managed ns/pair |
| --- | --- | --- | ---: | ---: |
| 0.5.1 | 0.5.1 | yes | 18.41 | 119.68 |
| develop | develop | no | 36.38 | 126.83 |
| candidate | develop | yes | 18.51 | 105.17 |
| develop | candidate | no | 35.92 | 116.93 |
| candidate | candidate | yes | 17.90 | 107.62 |

With the original develop library, changing just the JAR removed
almost all the plain loss. Swapping just the library left the allocation
and most of the cost. The native prologue changes are smaller contributors.
These single-process checks isolate mechanisms. Only the balanced
comparisons above support directional conclusions.

[Stages.kt](Stages.kt) also measures batches of 50,000 calls after 10 warmup
passes. Each cell below is the median of nine batches from one fresh JVM.
Bytes are calling-thread JVM allocations from ThreadMXBean.
[Develop samples](probes/develop.csv) and [candidate samples](probes/candidate.csv)
retain all measured batches.

| Stage | Develop ns | Candidate ns | Develop bytes | Candidate bytes |
| --- | ---: | ---: | ---: | ---: |
| Capture, native create and pointer store | 14.90 | 14.48 | 0 | 0 |
| Typed native drop from pointer array | 11.52 | 10.92 | 0 | 0 |
| Plain public create into array | 31.88 | 31.38 | 32 | 32 |
| Plain explicit close from array | 14.70 | 13.30 | 0 | 0 |
| Managed public create into array | 99.83 | 78.57 | 136 | 112 |
| Managed explicit close including cancellation | 38.76 | 35.80 | 0 | 0 |
| Immediate plain pair | 36.02 | 18.25 | 32 | 0 |
| Immediate managed pair | 127.01 | 107.46 | 136 | 112 |

An escaping plain owner still costs 32 bytes. Only the immediate pair
eliminates that allocation. The managed pair saves 24 bytes even when
the wrapper escapes. Managed registration and cancellation still cost
time. Split stages change object lifetimes, array traffic, allocator
reuse and JIT decisions. Adding their times cannot reconstruct the
immediate pair. These runs exclude asynchronous collection latency.

## Correctness

The [validation commands](replay.md#validation) passed. Workspace tests
ran 802 tests successfully with one ignored. The sanitized examples
then ran that ignored header test separately. All 480 snapshot files
matched. Formatting and Clippy with warnings denied passed. The full
boundary suite passed, including reentrant error capture, late cleanup,
owned callbacks, isolated workers and the checked-JNI lifecycle run.

The separate [checked runs](replay.md) verify signed 64-bit values,
synchronous single drops, repeated close, stale reads and a live sibling.
An injected constructor failure before ownership registration on each
path dropped exactly once and preserved throwable identity. The
[lifecycle tests](../../covertest-kotlin/kotlin/io/prebindgen/covertest/GcHandles.kt)
use isolated native counters for transfer, consumption, concurrent use,
preflight rejection and recovery, failed registration, abandoned resources
and already settled wrappers. The deterministic probe cannot model every
possible JVM allocation failure or promise a collection deadline.

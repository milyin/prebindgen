# Short scalar echo on reviewed develop

[Issue 1171](https://github.com/milyin/prebindgen/issues/1171) concerns Kotlin
callers of generated scalar JNI bindings. In the [review](https://github.com/milyin/prebindgen/issues/1042#issuecomment-8138657623)
the checked call `echoScalar(i.toLong(), ::fail)` took 13.26 ns on 0.5.1
and 14.36 ns on develop on one busy CPU. The question is whether the short
loop still loses time under low load.

## Protocol fixed before timing

Build clean 0.5.1 (A, `5e149f869710dfb71162c5af854c20e3ccb44cef`) and
develop (B, `a44c87f10568f731a7ca24f9f9676d8ef0788550`) once with the
same fixture and tools. Check JNI separately. Pin fresh JVMs to CPU 5
(sibling 1), with 256 MiB initial and maximum heap. Use unchanged
[compare.py](../compare.py) with `--calls --iterations 80000 --warmup 10
--batches 9 --jvms 2` per block. Alternate ABBA and BAAB for eight blocks
in each series, starting ABBA in series 1 and BAAB in series 2. Run the
[1,600,000-call control](../integrated.md#reproduce) separately with the
same schedule and counts of warmup and timed batches.

Sample Linux CPU time throughout. Wait for a low-load window before
each block. Exclude and repeat a whole block in the same order if other
work averages over one logical CPU across this eight-thread host, over
10% busy on the sibling or over 5% competing on the pinned CPU, or a
one-second sample shows over three CPUs busy outside the pinned CPU.
Estimate competing time by subtracting child CPU time from busy time.
Keep excluded blocks separately. No exclusion based on timings.

Use the median ns/call of each JVM. Report adjacent pairs (1–2 and 3–4)
as 100 × (B/A − 1), also split by order. For each build compare its second
and first JVM in the block. Assess echo alone. Use the geometric mean of
both ratios per block to balance order. For the 16 sorted block ratios,
use ranks 4 and 13 as a sign interval for the median (97.87% coverage
assuming independent continuous observations with a common median).
Treat a loss as confirmed if the lower bound exceeds 1, both series and
both pooled orders have positive median paired changes and the pooled
median loss exceeds the larger build's median absolute repeat change.
Investigate and correct such a loss. If both series have nonpositive
median paired changes and the upper bound is at most 1, the loss did
not reproduce. Otherwise run two more short series with the same design
and report all four, using ranks 10 and 23 of 32 for the combined check.
Flag any residual ambiguity. Intervals describe scatter under these
assumptions, with no guarantee after adaptive repetition.

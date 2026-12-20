# Borrowed 64-Long input protocol

Freeze before timing. Use the same host, default Cargo release settings,
Kotlin compiler and JVM for A (0.5.1) and B (pinned develop). Verify the
timed artifacts first in separate checked-JNI processes. Check shared
ones and distinct signed high-bit leaves twice on the same roots, then
isolate each leaf. Time without checked JNI, pinned to one logical CPU,
with G1, a fixed 256 MiB heap and -Xbatch.

One path per fresh JVM. Reuse the original shared all-ones tree built
before warmup. Accumulate generated public call results into a Long
and check 64 × count after each batch, including warmup. Retain all
batches. Use 20 warmup and 9 measured batches. Match counts within
each comparison, allowing smaller batches for whole-object traversal.

| A control | B | Calls per batch on each build |
| --- | --- | ---: |
| Flat (primary) | Reconstruct | 100000 |
| Whole object (context) | Reconstruct | 3000 |

Run 24 rounds of both comparisons. Within each comparison use the
[handle schedule and scoring](../bench-gc-handles/comparison/protocol.md),
ABBA on odd rounds and BAAB on even rounds. Run flat first in rounds
1, 2, 5, 6, … and object first otherwise. Reuse identical artifacts.
Use the median measured ns/call per JVM. Pair adjacent JVMs within
each comparison, average the two log(B/A) values per round and take
the median across rounds. Report changes as 100 × expm1(log change).

Keep the handle analyzer's conservative two-sided sign interval budget
of 0.05/4 even with just two comparisons. Assume independent rounds
with a common median. Use the larger of the builds' nearest-rank p90
absolute log ratios between identical repeats within each round as the
symmetric noise band. Call a direction only if the entire interval lies
outside the band and both launch-order medians agree in sign. Otherwise
report inconclusive. No extensions or exclusions based on outcomes.

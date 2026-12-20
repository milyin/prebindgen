# JNI handle comparison protocol

Fixed before timing. Use the same one-field Rust tokens and Kotlin caller,
with the shared callback fixture builder, for 0.5.1 (A) and develop (B).
Check each with and without destructor tracing under checked JNI. Time only
untraced release artifacts, with checked JNI off. Use one host and one
controller, 256 MiB fixed heap, G1, -Xbatch, pinned to one logical CPU.

Run 24 rounds, ABBA on odd rounds and BAAB on even rounds. Each letter
starts a fresh JVM, reusing the exact A or B artifacts. Each JVM runs
10 warmup and 9 measured passes. Alternate forward and reverse order of
plain read, managed read (250,000 calls each), plain create + close and
managed create + close (50,000 each). Keep all batches. Validate every
sink, including warmup. No timing of abandoned wrappers or Cleaner latency.

Per case, take each JVM's median ns/op. Split each round into adjacent
pairs, form log(B/A) for each pair and average the two logs within the
round. Estimate the median round score and a two-sided binomial sign
interval, using the narrowest symmetric order-statistic interval with
tail sum at most 0.05/4 per case. Convert log changes to percentages with
100 × expm1. Rounds are the units for uncertainty, assuming independent
rounds with a common median. Shared-host drift can violate this.

For each build, use the nearest-rank 90th percentile of the 24 absolute
within-round log ratios between its identical-artifact repeats. Use the
larger percentile as a symmetric log noise band. Report a directional
difference only when the entire interval lies beyond that band and the
medians for both pair orders agree in sign with it. Otherwise report
inconclusive. This empirical filter is conservative and does not establish
equivalence. Do not select batches or extend the sample based on results.

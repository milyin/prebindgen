# Unlabelled JNI takeBatch with balanced launch order

## Protocol fixed before timing

[Task 1027](https://github.com/milyin/prebindgen/issues/1027) follows the
[integrated comparison](integrated.md). Use its unchanged fixture and tools,
clean 0.5.1 (`5e149f869710dfb71162c5af854c20e3ccb44cef`, A) and clean
develop (`421ff0d7a835a158f01f98332cc0112ded04da2a`, B). Build once per
revision, validate separately and reuse the exact same artifacts throughout.

* Run two separate series, each with **64 isolated rounds** followed by
  **16 directional control rounds**. Use 800,000 iterations with
  `--directions --only batchInNull` and 80,000 with `--directions`,
  respectively. Keep the 256 MiB heap, CPUs 4,6,8,10, ten warmup and nine
  timed batches per case. Keep every sample. No adaptive stopping.
* Each round runs four fresh JVMs sequentially. Alternate ABBA and BAAB
  starting with ABBA in series 1 and BAAB in series 2. Compare positions
  1–2 and 3–4 as adjacent pairs. Each build repeats once per round.
* Take each JVM's median ns per 16-row call. For each pair form the log
  ratio log(B/A). Average both log ratios in the round to give each order
  equal weight. Estimate the median of those independent round scores.
  Transform scores back with 100 × (exp(score) − 1). Positive means slower.
* Use a two-sided sign interval for the population median in each series.
  Take the largest rank index k with twice the fair binomial lower tail
  through k−1 at most 0.025, using sorted scores k and n+1−k (one-based).
  This gives at least 95% simultaneous coverage for the two primary
  medians by the union bound, assuming independent rounds with a stable
  median within each series. Use the larger upper endpoint to bound
  slowdown across both. Treat controls separately as descriptive.
* Call a loss repeatable only if both isolated intervals lie above zero,
  an improvement only if both lie below. Otherwise leave the margin
  unresolved. Show both pair orders separately, same-build absolute
  repeat changes, and the range of estimates omitting one round at a time.
  Do not set a release threshold or infer equivalence.

# JNI storage with optional boxed labels

## Protocol fixed before timing

Compare A (0.5.1, `5e149f869710dfb71162c5af854c20e3ccb44cef`) and B
(develop including #1102, `d3c244420de6af454639a20e293b825f29917dec`).
Use fresh git archives and release builds of perftest-kotlin. Append
[retained handlers](callbacks.rs) and their public declarations only to
B's benchmark copy of the labelled fixture. Run [the common caller](Bench.kt)
separately under checked JNI on both builds before collecting any times.

* Use one host, pin each JVM to CPU 4, Temurin 17, 256 MiB fixed heap,
  G1, two active processors and synchronous compilation (`-Xbatch`).
  Leave checked JNI off for timing. No concurrent benchmark launches.
* Run two complete series of 16 rounds, repeating **every** case even if
  the first series looks clear. Alternate ABBA and BAAB by round, starting
  ABBA in series one and BAAB in series two. Reuse identical library and
  jar bytes for each build. No outlier removal or early stopping.
* Each fresh JVM does ten warmup passes then nine measured passes.
  Alternate null-first and text-first passes, starting null-first.
  For each label, time take, get, retained item callback (16,000 calls
  each), then slice put, vector get, retained batch callback (1,000
  calls each, 16 rows per call). Prepare inputs and handlers once.
  Seed each size and check put results outside timing. Accumulate id
  or list size for reads and callbacks, as in the original caller.
* For each operation and label separately, use median ns per complete
  call in each JVM. Follow the [balanced comparison](../bench-callbacks/balanced.md).
  Pair adjacent launches, take log(B/A) in each pair and average both
  logs in a round. Report the series median round score and sorted
  ranks 4 and 13 as a sign interval, transforming logs with
  `100 * (exp(x) - 1)`. Assuming independent rounds with a common
  continuous median, coverage is 97.87% per series, at least 95% for
  both series of one case together. No simultaneous claim across cases.
* Call a loss only if both intervals lie above zero and both launch
  orders' median changes are positive in both series. Apply the mirror
  rule for a gain. Otherwise leave the direction unresolved after
  the repeat. Show same-build absolute percentage changes within rounds
  as noise diagnostics. No equivalence threshold or release verdict.

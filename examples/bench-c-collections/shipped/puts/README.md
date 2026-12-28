# C slice writes on a quieter core

**Writing 16 unlabelled rows took 4.65% and 4.76% longer on develop.**
For a C caller replacing the same batch, the median paired cost rose
by 2.36 and 2.45 ns per call. Both builds still allocated one 640-byte
block per write. This was the only case to clear the slowdown rule
in both series.

The [original comparison](../timings.md) found a similar increase
(4.50–4.75%), but same-build p90 ranged from 8.31% to 32.81%.
Here it fell to 2.30% and 2.72%. Develop was slower in 15 of 16
rounds each time, including 15 of 16 ABBA and 15 of 16 BAAB rounds
across the two series. Thread CPU changed by +4.67% and +4.76%.

- **Empty writes** took 2.73–3.15% longer across the two duplicate
  controls. The label flag has no effect on a zero-length input.
  Only the flag-on case in series 1 cleared the rule. A small loss
  remains plausible.
- **Labelled 16-row writes** changed by −0.85% and −0.11%. Neither
  series reached 14 agreeing rounds or exceeded noise.

These results apply to the complete call on this host and these
binaries. They leave the source of the extra time open. The p90 rule
gives no confidence bound, and unresolved cases do not establish parity.

The [follow-up on develop](placement/README.md) reproduced the
loss and compared the same storage loop at both linked positions.
Matching the positions removed the slower median at both offsets.
The remaining wrapper cost is unresolved.

[Empty writes at matched offsets](empty/README.md) compare the live
array with the null view used to clear storage. Both retained a slower
median at both positions. Neither cleared the rule in both series.

## Paired results

A and B are median wall ns per call across 32 launches of 0.5.1 and
develop respectively. The [original rule](../README.md#timing-protocol)
uses the two launches of each build within each round. Divide B's
mean wall ns per call by A's, subtract one and multiply by 100. The table
gives the median of those 16 changes with inclusive quartiles. ABBA
and BAAB give medians for the eight rounds in each order. A positive
change means develop took longer.

A series clears the rule for a case when at least 14 rounds agree with
the median's sign and its magnitude exceeds the inclusive p90 of 32
same-build differences, `100 × |second / first − 1|`. CPU uses the
same pairing with thread CPU time. Off CPU is the inclusive p90 of
`100 × (1 − thread CPU / wall)` across 64 launches. The latter two
columns help diagnose scheduling effects. Only wall time decides.

| Series | Rows | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA % | BAAB % | Agree | p90 % | CPU % | Off CPU p90 % | Clears rule |
|---:|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|
| 1 | 0 | no | 8.04 | 8.27 | +2.81 [+2.40, +3.02] | +2.40 | +2.82 | 15/16 | 5.38 | +2.81 | 0.01 | no |
| 1 | 0 | yes | 8.04 | 8.25 | +2.94 [+2.36, +3.34] | +3.28 | +2.54 | 16/16 | 1.66 | +2.94 | 0.02 | yes |
| 1 | 16 | no | 50.74 | 53.19 | +4.65 [+4.20, +4.96] | +4.79 | +4.52 | 15/16 | 2.30 | +4.67 | 0.01 | yes |
| 1 | 16 | yes | 732.98 | 728.58 | -0.85 [-2.07, -0.02] | -1.07 | -0.29 | 12/16 | 3.98 | -0.84 | 0.01 | no |
| 2 | 0 | no | 8.08 | 8.29 | +2.73 [+2.10, +3.60] | +2.38 | +3.74 | 14/16 | 5.88 | +2.73 | 0.01 | no |
| 2 | 0 | yes | 8.07 | 8.31 | +3.15 [+2.31, +5.11] | +2.52 | +3.66 | 15/16 | 8.14 | +3.13 | 0.04 | no |
| 2 | 16 | no | 51.46 | 53.35 | +4.76 [+4.44, +5.33] | +4.69 | +4.78 | 15/16 | 2.72 | +4.76 | 0.03 | yes |
| 2 | 16 | yes | 737.00 | 734.43 | -0.11 [-0.72, +0.99] | +0.08 | -0.22 | 9/16 | 5.83 | -0.11 | 0.01 | no |

## Host activity

Both series ran on CPU 3 of a shared Intel Core i7-7700K on 28 December
2026. CPU 7 shares its core. In the five seconds before each invocation
CPU 3 and CPU 7 were 4.31% and 5.49% busy, then 3.43% and 4.73%.
Builds finished before sampling. No concurrent compiler or Cargo jobs
were observed during timing. These were the only two attempts.

| Series | UTC | CPU 3 busy | CPU 7 busy | Load at start (1, 5, 15 min) | Load at end |
|---|---|---:|---:|---|---|
| 1 | 08:04:33–08:05:47 | 100% | 2.33% | 3.12, 3.61, 3.67 | 1.96, 3.16, 3.51 |
| 2 | 08:06:05–08:07:17 | 100% | 3.33% | 1.48, 2.97, 3.44 | 1.36, 2.63, 3.28 |

Busy time excludes idle and I/O wait ticks. The recorded intervals
include the sampler's separate Valgrind and count checks.

| Series | Wall and thread CPU | Summary | Counts | Pins, hashes and load |
|---|---|---|---|---|
| 1 | [256 samples](results/storage-100/samples.csv) | [Paired](results/storage-100/summary.json) | [16 samples](results/storage-100/counts.csv) | [Record](results/provenance.json) |
| 2 | [256 samples](series-2/results/storage-100/samples.csv) | [Paired](series-2/results/storage-100/summary.json) | [16 samples](series-2/results/storage-100/counts.csv) | [Record](series-2/results/provenance.json) |

## What ran

The unchanged [C driver](../driver.c) used
`storage_put_slice(s, rows, n)` on [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and `labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, n})`
on [integrated develop](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f).
The caller builds the rows once, with absent labels or independent
13-byte strings, and seeds storage before timing. Each call
clones the borrowed slice, replaces the previous batch of the same
size and drops it. See the [old](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-flat/src/lib.rs#L250-L252)
and [new](https://github.com/milyin/prebindgen/blob/fbcadc373d4d01418d48952cf1cc1fa86deec83f/examples/perftest-flat/src/labelled_storage.rs#L52-L54)
storage functions. Both empty settings write zero rows. Clearing
nonempty storage is a separate correctness check.

Each series starts a fresh sampler with seed 989. It shuffles the four
cases within each of 16 rounds and alternates ABBA and BAAB. Each
launch warms up for 100 calls, doubles the call count until a pass
takes at least 50 ms, then times twice that many calls. The target is
nominal. All launches are included. Thread CPU and wall times bracket
the same calls. Setup, calibration, final checks and teardown are outside
both clocks.

## Checks outside timing

The [shipped checks](../README.md#caller-and-ownership) compare the
generated Rust and headers with each pin and check the direct cast
and borrowed slice construction on develop. The driver checks row
order, fields and label lengths, releases the input, destroys storage
and checks independent results across successive drops. C ASan/UBSan
with leak detection passed against uninstrumented Rust release libraries.
Separate Valgrind runs reported zero errors and balanced whole-process
allocations and frees for the storage client (487 on A and 467 on B).

The [counter](../../storage/counter.c) runs in a separate executable.
Each process counts 1,000 calls after warmup. Two processes per build
and case in every series reproduced the [original counts](../results/storage-100/counts.csv).
Both builds made zero reallocations.

| Input | Allocations per call | Bytes requested | Frees |
|---|---:|---:|---:|
| Empty, either setting | 0 | 0 | 0 |
| 16 without labels | 1 | 640 | 1 |
| 16 with labels | 33 | 1,232 | 33 |

## Reproduce

From the repository root with both measured commits in Git, replay
the original evidence and this [write comparison](https://github.com/milyin/prebindgen/issues/1180).

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/repeat.py"
python3 -B "$bench/puts/series.py"
```

For fresh samples, use the [shipped build requirements](../README.md#build-and-verification).
Both clean Git archives used default features, locked dependencies,
Rust and Cargo 1.93.1 with release opt-level 3 for library and generator,
GCC 15.2 with `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, and glibc
2.43. Omit `--offline` if the locked crates need downloading. The first
invocation compiles and checks the C clients. Later invocations on the
same directory append a series using the frozen binaries. Check for
other builds and activity on both hardware threads before each series.
Choose an allowed quiet CPU and keep it fixed.

```sh
bench=examples/bench-c-collections/shipped
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$bench/measure.py" --build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$bench/puts/series.py" --measure "$out" --cpu "$cpu"
# Once both threads are quiet again
python3 -B "$bench/puts/series.py" --measure "$out" --cpu "$cpu"
```

Artifact hashes are checked before and after each series. Local build
paths can change hashes across builds. Replay checks the pinned snapshots,
driver and harness hashes, common build records, launch slots, checksums,
counts and wall summaries. It recomputes the order, CPU and load
diagnostics from the raw records.

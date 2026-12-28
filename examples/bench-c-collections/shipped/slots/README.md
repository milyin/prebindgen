# C single-row writes and output slots

See the [borrowed-write follow-up](recovery) for the direct clone change,
its remaining unlabelled cost and the getter controls.

C callers who reuse one row pay more for three writes on integrated
develop. For example, changing `storage_put_by_read(s, &p)` to
`labelled_storage_put_by_read(s, &p)` with a null label raised the median
cost from 10.71 to 14.20 ns in the first series. The caller still keeps
the same input. Measuring only an ordinary getter misses this cost.

**Repeatable losses.** Each of these cases was slower in all 32 rounds,
including both launch orders. Each exceeded its own same-build noise
threshold in both series.

- Shared writes with a null label took 32.91% and 33.27% longer.
- Shared writes with text took 5.63% and 5.71% longer.
- Writes that update a null-labelled row took 9.69% and 9.95% longer.

**Added allocations.** None. Both builds allocate one 40-byte block
per null-label write. The text adds two allocations and 38 bytes.

**Unresolved cases.** The text update was slower in 30 of 32 rounds
(+3.26% and +3.23%), below noise both times. Both null-label getters
were slower in 31 of 32 rounds. Live replacement (+8.56%, +8.77%)
cleared the rule only in series one. Vacant initialization (+10.73%,
+11.37%) cleared it in neither. With text, live replacement (−4.28%,
−3.69%) and vacant initialization (−2.33%, −0.39%) tended faster.
Neither gain resolved. These results leave parity open.

## Allocations per call

Both builds returned the following counts in both series. Each process
counts 1,000 calls after warmup. Two independent processes per side
and case gave the same integers. Bytes are requested bytes. The live
getter includes replacement and the vacant getter includes cleanup.

| Call | Label | Allocations | Bytes | Reallocations | Frees |
|---|---|---:|---:|---:|---:|
| Shared write | null | 1 | 40 | 0 | 1 |
| Shared write | text | 3 | 78 | 0 | 3 |
| Write and update | null | 1 | 40 | 0 | 1 |
| Write and update | text | 3 | 78 | 0 | 3 |
| Live replacement | null | 0 | 0 | 0 | 0 |
| Live replacement | text | 2 | 38 | 0 | 2 |
| Vacant initialization | null | 0 | 0 | 0 | 0 |
| Vacant initialization | text | 2 | 38 | 0 | 2 |

## Paired timings

A and B are median wall ns per call over 32 launches of 0.5.1 and
develop respectively. Wall gives paired median change and inclusive
quartiles. ABBA and BAAB split the 16 paired changes by launch order.
Agree counts rounds with the median's sign. Noise is same-build p90.
CPU uses the same pairing with thread CPU time. Off CPU gives inclusive
p90 of `100 × (1 − thread CPU / wall)` across all 64 launches.
The [timing rule](#timing-protocol) uses wall time.

| Series | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears rule |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | `put_by_read` | null | 10.71 | 14.20 | +32.91 [+32.02, +34.48] | +33.63 | +32.51 | 16/16 | 6.28 | +32.92 | 0.02 | yes |
| 1 | `put_by_read` | text | 29.80 | 31.56 | +5.63 [+4.87, +6.78] | +5.97 | +5.14 | 16/16 | 4.68 | +5.63 | 0.02 | yes |
| 1 | `put_by_read_and_update` | null | 12.33 | 13.46 | +9.69 [+9.23, +13.26] | +9.92 | +9.59 | 16/16 | 7.82 | +9.69 | 0.02 | yes |
| 1 | `put_by_read_and_update` | text | 31.31 | 32.35 | +3.26 [+2.89, +5.42] | +3.24 | +3.41 | 15/16 | 13.67 | +3.25 | 0.02 | no |
| 1 | `get_into_init` | null | 4.00 | 4.34 | +8.56 [+8.26, +9.83] | +8.53 | +9.35 | 16/16 | 7.39 | +8.55 | 0.02 | yes |
| 1 | `get_into_init` | text | 22.39 | 21.58 | -4.28 [-4.91, -3.73] | -4.06 | -4.78 | 16/16 | 7.04 | -4.28 | 0.02 | no |
| 1 | `get_into_uninit` | null | 3.67 | 4.07 | +10.73 [+9.80, +12.56] | +10.90 | +9.50 | 15/16 | 16.13 | +10.73 | 0.02 | no |
| 1 | `get_into_uninit` | text | 21.98 | 21.70 | -2.33 [-5.01, +0.41] | -5.99 | -0.03 | 11/16 | 18.77 | -2.32 | 0.03 | no |
| 2 | `put_by_read` | null | 10.47 | 13.97 | +33.27 [+32.02, +34.92] | +32.58 | +33.76 | 16/16 | 6.23 | +33.26 | 0.02 | yes |
| 2 | `put_by_read` | text | 29.44 | 31.13 | +5.71 [+5.07, +7.00] | +5.90 | +5.55 | 16/16 | 4.33 | +5.71 | 0.02 | yes |
| 2 | `put_by_read_and_update` | null | 12.32 | 13.51 | +9.95 [+8.01, +10.50] | +9.56 | +10.38 | 16/16 | 6.61 | +9.96 | 0.01 | yes |
| 2 | `put_by_read_and_update` | text | 30.59 | 31.62 | +3.23 [+2.22, +3.88] | +3.51 | +3.01 | 15/16 | 12.41 | +3.24 | 0.02 | no |
| 2 | `get_into_init` | null | 3.93 | 4.28 | +8.77 [+8.22, +9.78] | +9.45 | +8.55 | 15/16 | 15.05 | +8.77 | 0.02 | no |
| 2 | `get_into_init` | text | 22.16 | 21.19 | -3.69 [-4.37, -2.62] | -3.81 | -3.50 | 15/16 | 9.88 | -3.70 | 0.02 | no |
| 2 | `get_into_uninit` | null | 3.60 | 4.00 | +11.37 [+10.83, +11.98] | +11.45 | +11.37 | 16/16 | 13.59 | +11.40 | 0.02 | no |
| 2 | `get_into_uninit` | text | 21.41 | 21.27 | -0.39 [-1.20, +0.78] | -0.01 | -1.14 | 9/16 | 4.97 | -0.40 | 0.01 | no |

Both [series one](results/series-1) and [series two](results/series-2)
include raw wall and thread CPU times, call counts, checksums, allocator
records and summaries. All 1,024 launches and 64 count records are included.

## Host activity

Both series ran on CPU 3 of a shared Intel Core i7-7700K on 28 December
2026. CPU 7 shares its core. Sampling began after the Java and build
workloads subsided. The five seconds before each series saw CPU 3 and
CPU 7 at 3.02% and 3.27% busy, then 5.85% and 4.67%. Busy time excludes
idle and I/O wait. Load averages are for one, five and fifteen minutes.
The intervals include the sampler's separate validation and count runs.

| Series | UTC | CPU 3 busy | CPU 7 busy | Load before | Load after |
|---|---|---:|---:|---|---|
| 1 | 10:46:18–10:48:48 | 100% | 4.79% | 2.85, 6.42, 5.87 | 1.43, 4.38, 5.18 |
| 2 | 10:48:58–10:51:27 | 100% | 3.17% | 1.21, 4.24, 5.12 | 1.43, 3.13, 4.57 |

An independent [host log](results/host.csv) sampled load, cumulative
CPU ticks and process counts about every two seconds on CPU 0.
It saw one Java process at 10:51:17 and five build processes
(`cargo`, `rustc`, `cc1` or `ld`) at 10:51:27, just after the final
CPU tick reading. Other samples during the two runs saw none.
Brief interference is possible. As a sensitivity check, omitting only
the last round of series two changes each median by less than 0.35
percentage points. The three slower writes still show +33.17%, +5.79%
and +10.30% respectively. All decisions use the full 16 rounds.

## What the caller does

The [driver](slots.c) uses each release's own generated declarations and
the [0.5.1 loops](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L217-L272)
as the workload. Every case starts with a stored row of the same label
kind as its input or output. The label is either null or the 14 bytes
of `hello, payload`. Storage creation, seeding, final checks and teardown
are outside the sample.

| 0.5.1 | Integrated develop | Work inside the loop |
|---|---|---|
| `storage_put_by_read(s, &p)` | `labelled_storage_put_by_read(s, &p)` | Replace the stored clone from the same caller-owned row. |
| `storage_put_by_read_and_update(s, &p)` | `labelled_storage_put_by_read_and_update(s, &p)` | Store the previous sequence and advance the caller by one. |
| `storage_get_into_init(s, &p)` | `labelled_storage_get_into_init(s, &p)` | Replace a live row, check success and sum the ID. Drop the last row after timing. |
| `storage_get_into_uninit(s, &p)` | `labelled_storage_get_into_uninit(s, &p)` | Fill a vacant slot, check success, sum the ID and release any present owner each time. |

On both sides, the vacant loop uses the generated row destructor for a
present label. The original loop called `string_drop` on that field.
A null label owns nothing. The [cleanup comparison](cleanup) measures
the original field cleanup against the documented unconditional record
drop and keeps this conditional loop as a control.

Both getters stop on an unexpected absence before touching the result.
Assertions are required at compile time.
The puts have a zero checksum. Getters must sum to 55 times the call
count. For updates, the driver starts at zero and bounds every batch
including warmup and calibration by the remaining signed 32-bit range.
At the end the caller must have the total call count and storage one
less. The shared input must retain sequence 7.

### Ownership checks

Both clients check that empty storage preserves the live label pointer
and all scalar fields. For the vacant slot they compare only a byte
pattern on absence. They check the original caller label pointer after
both puts, change sequence 41 to 73 before the update to catch a stale
clone, and verify 73 in storage and 74 in the caller. Multiple returned
labels have distinct addresses and survive release of the caller,
storage and other results. The C string interface exposes length only.

The untimed [glibc counter](../../storage/counter.c) checks zero frees
on absence and vacant success. Replacing the old nonempty string frees
two blocks, one box and one buffer, even if the new value has no label.
Each final drop frees exactly those two blocks for a present string or
none for null. Memory tools run separately on the same exercises.

In both builds, C ASan and UBSan with leak detection passed against
uninstrumented Rust release libraries. Separate Valgrind 3.26.0 runs
reported zero errors with 1,269 allocations, 1,269 frees and 36,868
bytes each. Forcing either seeded getter to return absence with GNU
ld's `--wrap` aborted at the success check on both builds. Both clients
also rejected `-DNDEBUG` at compile time.

## Timing protocol

The [runner](series.py) uses the [shipped rule](../README.md#timing-protocol)
and the existing [sampler](../../storage/run.py). Each series shuffles
eight cases with seed 989 in each of 16 rounds. Even rounds starting at
zero launch ABBA, odd rounds BAAB. Each process warms up 100 calls,
doubles batches to at least 50 ms, then times double the last batch.
The 100 ms target is nominal. Each count process instead measures
1,000 calls after 100 warmups. The timer excludes the counter.

For each round, divide the mean wall ns per call of the two develop
launches by the mean of the two 0.5.1 launches. Subtract one and
multiply by 100. A positive change means develop took longer. A series
clears the rule if at least 14 of 16 changes agree with the median's
sign and its magnitude exceeds the inclusive p90 of the 32 same-build
differences `100 × |second / first − 1|`. The comparison uses unrounded
values. Only wall time decides. A repeatable loss must clear this rule
in both quiet series. A result below the threshold leaves the difference
open. These measurements describe the complete calls on this host and
cannot separate code placement, compiler choices and wrapper costs.

## Build and replay

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [integrated develop](https://github.com/milyin/prebindgen/tree/1b1de80af3b68f68b9060c2319a87a8a7f23b29d).
The [shipped builder](../measure.py) uses clean Git archives, default
features, locked dependencies and the normal link. It compares each
generated header and Rust wrapper to its Git snapshot. Both the generator
and library use release opt-level 3 without debug assertions. The C clients
use GCC 15.2 with `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`.
[Provenance](results/provenance.json) records commands, tools, profiles,
SHA-256 hashes and host readings. Each series checks the same artifacts
before and after sampling. Local build paths can change binary hashes.

Replay from the repository root with both commits available. This
checks the records, ordering, checksums, counts, summaries and snapshots,
then prints the order splits and CPU diagnostics.

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/slots/series.py"
python3 -B "$bench/repeat.py"
python3 -B "$bench/repeat_offsets.py"
python3 -B "$bench/puts/series.py"
python3 -B "$bench/puts/placement/placement.py"
python3 -B "$bench/puts/empty/empty.py"
```

For fresh measurements use x86-64 glibc Linux, Git, tar, Python 3, Rust
and Cargo 1.93.1, GCC with sanitizers, binutils and Valgrind. Omit
`--offline` to fetch missing locked crates. Check the allowed CPUs and
their siblings after building. Give JNI first use of a shared host and
wait for a quiet core before each invocation. Each measurement appends
one full series and replays the results so far.

```sh
runner=examples/bench-c-collections/shipped/slots/series.py
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$runner" --build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$runner" --measure "$out" --cpu "$cpu"
python3 -B "$runner" --measure "$out" --cpu "$cpu"
```

All six generated files matched the integrated snapshots. All 25
release tests passed, including the labelled ownership tests. To
repeat those additional checks after the fresh build, run the
following from the repository root in the same shell.

```sh
(
    set -eu
    cd "$out/callbacks/develop/source"
    generated=$(dirname "$(find target/release/build -path '*/perftest-c-*/out/labelled.h')")
    for file in examples/perftest-c/generated/*; do
        cmp "$file" "$generated/${file##*/}"
    done
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)
```

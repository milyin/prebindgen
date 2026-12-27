# Retained callback recheck on develop

[Issue 1140](https://github.com/milyin/prebindgen/issues/1140) revisits the
[original comparison](../README.md) with the same [driver](../dispatch.c),
locks, release profiles and [sampler](../../run.py). A is
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [develop](https://github.com/milyin/prebindgen/tree/7e4f562ffddeed5187ff8264a66b03ace9e9d938)
after the [callback fixture](https://github.com/milyin/prebindgen/pull/1137)
landed. The generator, runtime, perftest sources, generated bindings and
benchmark inputs match that PR's head.

## Results on 27 December 2026

**The unlabelled 16-row batch was slower in both series.** At 18 ms the
paired median rose 15.06% with 16/16 rounds slower. At 100 ms it rose
15.87% with 15/16 slower. Same-build p90 fell from 48.12% to 4.85% and
from 49.71% to 2.43%, respectively. Both increases now clear the
[repeatability rule](#how-to-read-the-measurements). Both launch orders
agree (8/8 and 8/8 slower at 18 ms, 7/8 and 8/8 at 100 ms). Paired
thread CPU increases of 15.07% and 15.87% closely track wall time.

A and B show median wall ns per dispatch. All changes below are paired
wall percentages. Agreement counts rounds in the median direction.

| Target | Dispatch | Label | A ns | B ns | Change | ABBA | BAAB | p90 noise | Agreement | Repeatable change |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| 18 ms | Batch | Absent | 18.237 | 20.954 | +15.06% | +14.94% | +15.22% | 4.85% | 16/16 | Slower |
| 100 ms | Batch | Absent | 18.160 | 21.063 | +15.87% | +16.15% | +15.87% | 2.43% | 15/16 | Slower |
| 18 ms | Batch | Present | 32.366 | 26.275 | −18.72% | −18.78% | −18.62% | 32.77% | 14/16 | No |
| 100 ms | Batch | Present | 32.458 | 26.205 | −19.07% | −18.81% | −19.97% | 11.67% | 16/16 | Faster |
| 18 ms | Item | Absent | 4.289 | 4.349 | +0.39% | +0.68% | −0.14% | 11.95% | 9/16 | No |
| 100 ms | Item | Absent | 4.300 | 4.361 | +1.28% | +1.36% | +1.13% | 18.02% | 13/16 | No |
| 18 ms | Item | Present | 5.288 | 5.217 | −0.98% | −1.52% | −0.63% | 14.76% | 11/16 | No |
| 100 ms | Item | Present | 5.347 | 5.252 | −1.11% | −2.50% | +0.51% | 12.61% | 9/16 | No |

Only the longer window resolved a gain for labelled batches. Neither
item comparison resolved a change. The two windows share one pair of
binaries and one host. The unlabelled loss includes the library call,
retained callback and C row loop. The comparison cannot separate these
costs, identify a generator cause or establish how the loss varies with
binary layout or hardware. Any isolation or repair belongs in separate work.

## Sampling conditions and checks

The i7-7700K allowed CPUs 0–7. Over ten seconds before building, CPU 4
was 1.81% busy and its sibling 0 was 2.01% busy, the lowest combined
activity among the four cores (changes in Linux CPU ticks excluding
idle and I/O wait). Both series ran pinned to CPU 4. Both builds finished
before measurement. A monitor pinned to CPU 1 checked once a second
from the count phase through timing and saw no concurrent Cargo, Rust,
C/C++ or Java compiler processes. The host was shared.

| Target | UTC interval including checks | Linux load averages at start (1, 5, 15 min) | At end |
|---|---|---|---|
| 18 ms | 00:01:42–00:01:56 | 5.53, 3.88, 3.72 | 4.66, 3.77, 3.68 |
| 100 ms | 00:01:56–00:03:14 | 4.66, 3.77, 3.68 | 2.39, 3.30, 3.53 |

The load averages include the preceding builds. During a 45-second
interval in the longer run, CPU 4 was 100% busy and CPU 0 was 3.66% busy.

Both generated C headers and Rust bindings matched their respective Git
snapshots byte for byte. Every timed call delivered once. Per-call checksums
were 7 and 20 for items, 2312 and 4080 for batches (absent and present).
The driver checked exactly one context drop. Seeding, handler registration,
verification and teardown stayed outside the timing windows.

**All 32 separate count samples** recorded zero allocations, reallocations,
requested bytes and frees during dispatch. Both counters passed the owned
string probe. Separate Valgrind runs over all four cases reported zero
errors and zero live bytes on both builds. Whole-process allocations and
frees balanced at 89 each on A and 85 each on B, including setup and teardown.

## How to read the measurements

For each case and window, [the storage rule](../../run.py) compares the
two builds' mean wall ns per call within each round. The change is the
median of the 16 percentages, `100 × (B / A − 1)`. ABBA and BAAB show
the medians for the eight rounds in each launch order. Thread CPU uses
the same pairing as a diagnostic. The decision uses wall time alone.

A change passes when at least 14 rounds agree with its sign and its
magnitude exceeds the inclusive p90 of 32 same-build differences
(`100 × |second / first − 1|`, two per round). Each window stands on
its own. The p90 measures variability in repeated launches, with no
confidence bound on the true change.

| Target | Raw times and checksums | Paired summary | Allocation counts | Revisions and SHA-256 |
|---|---|---|---|---|
| 18 ms | [256 samples](samples.csv) | [16 rounds](summary.json) | [16 samples](counts.csv) | [Builds](provenance.json) |
| 100 ms | [256 samples](repeat/samples.csv) | [16 rounds](repeat/summary.json) | [16 samples](repeat/counts.csv) | [Frozen builds](repeat/provenance.json) |

## Reproduce

From the repository root, replay the original series and then the recheck
without building anything. The last command verifies both new summaries and
prints the paired thread CPU and wall changes, including wall changes by
launch order.

```sh
cb=examples/bench-c-collections/storage/callbacks
python3 -B "$cb/compare.py"
python3 -B "$cb/repeat.py"
python3 -B "$cb/recheck.py"
```

For a fresh measurement, follow the [host requirements](../README.md#reproduce).
Check the allowed CPUs and their siblings first. Substitute a quiet allowed
CPU for 4 if necessary. `compare.py` waits for both builds before
sampling. The longer series reuses those artifacts.

```sh
cb=examples/bench-c-collections/storage/callbacks
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
out=$(mktemp -d)
rev=7e4f562ffddeed5187ff8264a66b03ace9e9d938
CARGO_BUILD_JOBS=3 python3 -B "$cb/compare.py" "$out" --cpu 4 --develop "$rev" --offline
python3 -B "$cb/repeat.py" "$out"
old=5e149f869710dfb71162c5af854c20e3ccb44cef
git show "$old:examples/perftest-c/include/perftest.h" | cmp - "$out/legacy/bindings.h"
git show "$old:examples/perftest-c/generated/perftest.rs" | cmp - "$out/legacy/bindings.rs"
for ext in h rs
do
    git show "$rev:examples/perftest-c/generated/labelled.$ext" | cmp - "$out/develop/bindings.$ext"
done
for side in legacy develop
do
    valgrind --leak-check=full --error-exitcode=9 "$out/$side/time"
done
```

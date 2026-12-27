# Retained C callback costs

This extends the [storage comparison](../README.md) for
[issue 1129](https://github.com/milyin/prebindgen/issues/1129). It runs
the shipped `perftest-c` libraries from
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and the [labelled callback fixture](https://github.com/milyin/prebindgen/tree/396926a6d051c03d4bb3f2d50a9f5205c8800b0a)
on the visible-record branch. The CSVs call these builds `legacy` and
`develop` respectively.

The [lower-noise recheck on develop](recheck/README.md) found a repeatable
loss for the unlabelled 16-row batch in both windows (+15.06% and +15.87%).
The [isolation runs](isolation/README.md) compare that workload with
constant callback work, direct C calls and controlled callback placement.
The original measurements follow.

## Results on 26 December 2026

**Follow up on the unlabelled batch.** It took longer in 30 of 32 paired
rounds across two runs on an Intel Core i7-7700K. The paired median increases
of 15.2% and 26.5% both fell below the same-build noise thresholds. Thread
CPU time showed the same direction (+21.0% and +27.0% using `cpu_ns` in
place of `wall_ns` in the paired calculation). Recheck this case on a quiet
host before attributing the difference to conversion or dispatch.

**No measured dispatch allocated.** The 32 count samples across both runs
all reported zero allocations, reallocations, requested bytes and frees per
call. The Rust string allocation probe passed in every counter process.
The release C header and Rust bindings for the new callbacks matched the
shipped snapshots byte for byte.

Wall times are median ns per dispatch. Change is the median paired change
against 0.5.1. Noise is the 90th percentile for the same binary. Agreement
counts rounds in the median direction out of 16. The repeat increased the
target duration from 18 to 100 ms on the same binaries. No wall-time change
cleared both criteria on this shared host, including the apparent gains.

| Run | Dispatch | Labels | 0.5.1 ns | New ns | Change | Noise | Agreement |
|---|---|---|---:|---:|---:|---:|---:|
| First | Item | Absent | 9.64 | 7.98 | −14.1% | 60.5% | 11 |
| First | Item | Present | 11.70 | 9.10 | −18.5% | 36.5% | 15 |
| First | Batch | Absent | 38.33 | 48.56 | +15.2% | 48.1% | 16 |
| First | Batch | Present | 62.66 | 39.63 | −37.1% | 50.2% | 16 |
| Repeat | Item | Absent | 8.81 | 7.50 | −12.9% | 38.1% | 10 |
| Repeat | Item | Present | 10.95 | 9.45 | −14.1% | 36.6% | 14 |
| Repeat | Batch | Absent | 32.17 | 42.27 | +26.5% | 49.7% | 14 |
| Repeat | Batch | Present | 59.90 | 39.35 | −31.3% | 34.8% | 16 |

See the [first summary](results/summary.json) and
[repeat summary](results/repeat/summary.json) for quartiles and counts per case.

## Work per dispatch

[One C driver](dispatch.c) calls a retained item handler on one row or a
retained batch handler on 16 rows. Both builds sum the same IDs (starting
at 7) and, for present labels, call the generated string length function
on each 13-byte string. Each row contributes its one-based position times
the sum of ID and length. Every loop checks that sum and the delivery count
outside the window. Populating storage, dropping the seed rows, registering
the handler and releasing it and storage are also outside both windows.
The driver checks one context drop per handler.

Both ABIs lend the records and labels. The 0.5.1 batch passes a pointer and
length, while the new batch passes a slice view. Neither callback has an
owned field or block to release during dispatch. The separate
[four-field batch](../../../perftest-c/c/retained_batch.h) does require
a row free. The [mixed smoke case](../../../perftest-c/c/retained_labelled.h)
checks order, field values, label presence and lifetime independently.

## Reproduce

On x86-64 glibc Linux, use Git with both revisions available, tar, Python
3.9+, Rust and Cargo, GNU C and Valgrind. Choose an allowed logical CPU
with `taskset -pc $$`. From the repository root, run

```sh
out=$(mktemp -d)
CARGO_BUILD_JOBS=4 python3 -B examples/bench-c-collections/storage/callbacks/compare.py "$out" --cpu 6 --offline
python3 -B examples/bench-c-collections/storage/callbacks/repeat.py "$out"
```

Omit `--offline` to populate Cargo's cache. Use an empty directory.
To measure another compatible revision, add `--develop <commit>`.
To verify the checked-in hashes, revisions, profiles, checksums, sample
and count grids, ordering and summary without compiling, run
both scripts without arguments.

```sh
python3 -B examples/bench-c-collections/storage/callbacks/compare.py
python3 -B examples/bench-c-collections/storage/callbacks/repeat.py
```

Each Git archive uses its own source, builder and runtime, with the
[legacy lock](../legacy.lock.snapshot) or the
[matching workspace lock](../../../bench-jni-storage/B.lock.snapshot).
Both the generator and cdylib use release optimization level 3. Each
executable links to the library beside it and verifies its location with
`dladdr`. The [provenance](results/provenance.json) records toolchains,
flags, revisions, input hashes and frozen artifact hashes.

The [storage sampler](../run.py) checks each timing executable under
Valgrind. The [counts](results/counts.csv) come from separate executables
linked with the [glibc counter](../counter.c). Each counting process first
checks interception on an owned string, then brackets 1,000 dispatches.
Two processes per build and case must agree. Bytes are allocator requests.

The [first samples](results/samples.csv) and [repeat](results/repeat/samples.csv)
include wall and thread CPU times. Each process warms 100 calls, doubles
the loop until at least 9 ms wall time (50 ms in the repeat), then measures
twice that many calls. The repeat uses the same pinned CPU and frozen
artifacts and rechecks the [counts](results/repeat/counts.csv). Each of 16 rounds shuffles the
four cases, running ABBA in even rounds and BAAB in odd rounds (A is
0.5.1). The [summary](results/summary.json) compares the mean wall ns per
dispatch of each build within each round. A repeatable change requires
at least 14 rounds in one direction and a paired median change larger in
magnitude than the 90th percentile of the 32 absolute within-build
percentage changes for that case. These end-to-end costs include caller
work and the string length calls. They cannot isolate the generator.

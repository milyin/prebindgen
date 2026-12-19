# JNI record list round trips

[Task 998](https://github.com/milyin/prebindgen/issues/998) compares the public
`List<Payload>` echo on 0.5.1, develop and the change to input packing. All
three use the same Rust by-value echo and Kotlin equality checks from
[the original comparison](README.md#comparing-051-and-develop).

## Reproduce

Use the runner here for all three builds. Start with a clean checkout, cached
Cargo dependencies, Java 17 and Kotlin 2.1.0 on PATH. The CPU list selects
four physical cores on this Ryzen 7 5800H under Linux x86-64 on WSL2. Adjust
it for your machine. Finish the builds before timing.

```bash
set -eu
bench=examples/bench-callbacks
work=$(mktemp -d)
git worktree add --detach "$work/main" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$work/develop" af5fbe3ef23b89b59de469b3a6410d29d51dcdd1
git worktree add --detach "$work/candidate" 5bf9109a74d51f1fef1209e19940a7e9c1ef7172
for rev in main develop candidate; do
    python3 "$bench/run.py" --checkout "$work/$rev" --output "$work/ext-$rev" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
done
variants=()
for suffix in '' Repeat; do
    for rev in main develop candidate; do
        variants+=(--variant "$rev$suffix=$work/ext-$rev")
    done
done
for suite in calls directions; do
    taskset -c 4,6,8,10 python3 "$bench/compare.py" "${variants[@]}" \
        --output "$work/$suite" --jvms 6 "--$suite" --iterations 80000
done
for rev in main develop candidate; do git worktree remove "$work/$rev"; done
```

The runner uses offline Cargo release defaults, rustc 1.93.0, Kotlin 2.1.0
and Temurin 17.0.21.1+2 with a fixed 256 MiB heap. Each build passes a
separate `-Xcheck:jni` validation JVM and a callback smoke test before timing.

## What the controls measure

The [initial two-round run](list-baseline.json) of the develop runner on the first two
revisions reproduced both losses. Median time per list went from 2,581 to
12,258 ns without labels and 10,943 to 21,871 ns with labels.
To repeat that check, use the same commands with
`bench="$work/develop/examples/bench-callbacks"` after adding the worktrees,
omit the candidate and the Repeat names, and use `--calls --jvms 2` at
80,000 iterations. The [first one-way check](list-probe.json) used the
updated runner and `--directions` with that same two-build rotation.

The new `--directions` mode isolates the two directions with the same 16
ordered payloads and null or present labels.

* `batchIn` passes the list to Rust by value, makes the vector observable
  with `black_box`, drops it and checks the returned count in Kotlin.
* `batchOut` passes a Boolean, clones a prebuilt Rust vector and checks every
  field of the returned list against the Kotlin reference.
* `--calls` times the full generated Kotlin wrapper and equality check.
  Inputs live across iterations. The caller does no packing or caching.
  The scalar and single-payload cases use 80,000 calls per batch. List
  cases use 5,000 calls per batch.

The controls include different Rust work and result checks. Their absolute
times do not add up to the echo. Compare each control across builds.

The generated input now snapshots the list once and packs record fields
into one JNI byte array with a used length. The existing bulk reader checks
ranges and decodes the Rust vector. The output transport stays unchanged.
Automatic packing applies to unconfigured top-level record lists with
scalar or text fields, including a single optional layer. Explicit
representations, handles and nested collections keep their existing paths.
To leave room for the length and hidden arguments, inference is restricted
to signatures with at most 125 parameters, each a leaf, sequence or bulk
input. The frame must fit a JVM byte array. Malformed UTF-16 goes through
the bulk validation error handler.

## Results

[Ordinary calls](list-calls.json) and [one-way controls](list-directions.json)
include the revision, build metadata, artifact hashes and every batch.
Each suite ran six rotations of six names. Each name used six fresh JVMs,
each with ten warmup and nine timed batches per case. The three Repeat names
reuse the same jars and native libraries in different rotation positions.

Times are median nanoseconds per call [min, max] across 12 JVM medians
per build. Changes are the median [min, max] of 12 paired percentage
changes, pairing within the same round and repeat group. Positive means
slower. Noise is the absolute percentage shift between the two groups of
six JVM medians for identical artifacts, in build order. It estimates
run-to-run variation on this host.

| Case | 0.5.1 | Develop | Candidate | Develop vs 0.5.1, % | Candidate vs 0.5.1, % | Candidate vs develop, % | Noise |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| echo | 6.66 [6.47, 6.91] | 8.10 [7.93, 8.35] | 8.07 [7.91, 8.26] | +21.17% [+15.58, +26.07] | +20.65% [+14.81, +24.45] | -0.32% [-3.15, +2.01] | 0.61%, 1.00%, 0.22% |
| payloadNull | 138.86 [135.14, 146.30] | 134.68 [131.12, 143.24] | 131.38 [129.81, 137.75] | -3.13% [-5.36, -0.47] | -4.70% [-9.39, -1.17] | -1.19% [-6.36, +0.98] | 1.01%, 0.25%, 0.32% |
| payloadString | 756.30 [738.49, 823.93] | 743.64 [725.19, 798.87] | 742.60 [715.23, 761.18] | -2.84% [-5.09, +2.24] | -2.02% [-7.62, +1.37] | -0.74% [-4.72, +2.14] | 0.80%, 1.65%, 0.45% |
| batchNull | 2602.41 [2543.72, 2719.28] | 12804.43 [12433.52, 13294.91] | 870.41 [819.92, 898.02] | +388.94% [+357.53, +402.13] | -66.92% [-68.77, -65.04] | -93.19% [-93.61, -92.99] | 0.19%, 0.99%, 0.73% |
| batchString | 11084.34 [10833.84, 11914.84] | 22170.84 [21893.12, 22767.71] | 3578.55 [3413.35, 3689.36] | +97.70% [+90.43, +106.63] | -68.05% [-69.06, -66.04] | -83.84% [-84.76, -83.25] | 0.60%, 0.50%, 0.91% |
| batchInNull | 239.82 [233.84, 286.98] | 11856.01 [11725.37, 12116.80] | 355.76 [331.18, 373.51] | +4843.55% [+4007.28, +4999.42] | +46.78% [+25.29, +56.24] | -97.00% [-97.23, -96.85] | 0.59%, 0.27%, 2.19% |
| batchInString | 5383.64 [5237.51, 5584.77] | 20380.93 [19944.58, 20896.28] | 1937.92 [1860.88, 2031.72] | +278.56% [+261.40, +298.97] | -63.69% [-66.68, -61.72] | -90.45% [-90.78, -90.25] | 0.13%, 1.07%, 0.79% |
| batchOutNull | 2884.53 [2740.12, 2974.39] | 567.39 [551.28, 589.76] | 562.20 [542.88, 578.50] | -80.40% [-81.12, -79.22] | -80.41% [-81.18, -79.51] | -1.00% [-3.32, +2.95] | 0.61%, 0.77%, 0.06% |
| batchOutString | 6887.14 [6587.50, 7212.07] | 1683.29 [1644.87, 1721.44] | 1873.27 [1829.07, 2031.11] | -75.48% [-76.78, -74.91] | -72.69% [-74.27, -69.77] | +11.60% [+6.54, +20.49] | 0.83%, 0.06%, 1.73% |

Both 16-row round trips improved in all 12 pairs against both baselines.
The candidate took **870 ns without labels** and **3,579 ns with labels**,
down 66.92% and 68.05% from 0.5.1 by median paired change. The largest
same-build shift for either list was 0.99%. No caller changes were needed.

The scalar echo still cost 20.65% more than 0.5.1. Its change from develop
was within same-build variation. That separate loss remains tracked in
[issue 1001](https://github.com/milyin/prebindgen/issues/1001).
The unlabeled single improved in every pair against 0.5.1. The labeled
single showed changes in both directions. Neither single is evidence for
attributing gains to this list change.

**One-way losses remain open.** Develop's input control rose from 240 to
11,856 ns without labels and from 5,384 to 20,381 ns with labels, while
both output controls improved over 0.5.1. That motivated changing input.
The candidate cut input time by 97.00% and 90.45% relative to develop.
The following two gaps exceed the measured same-build shifts.

* Unlabeled input alone still took 356 ns versus 240 ns on 0.5.1
  (+46.78% paired). Labeled input improved against both baselines.
* Labeled output alone took 1,873 ns versus 1,683 ns on develop (+11.60%
  paired). It was still 72.69% faster than 0.5.1. I compared the generated
  Rust and Kotlin `makeBatch` wrappers between develop and the candidate.
  Both bodies were identical. The controls share a JVM with other cases,
  and these timings do not establish the cause of the difference.

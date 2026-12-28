# JNI call and callback benchmark

See [short scalar echo](echo/README.md) for the low-load comparison,
error handling change and separate long-loop control.
See [integrated JNI timings](integrated.md) for the comparison with 0.5.1
after the list, scalar and retained callback changes landed together.
See [balanced takeBatch timings](balanced.md) for the follow-up on
unlabelled input, with separate launch orders and round-level intervals.

See [record list measurements](list-results.md) for the three-build comparison,
including the `--directions` input and output controls.
See [owned list input](input-results.md) for the follow-up, including how to
run a single directional case with `--only`.

Run from any directory with Cargo, a JDK and Kotlin 2.1 available:

```sh
KOTLINC=/path/to/kotlinc python3 examples/bench-callbacks/run.py --output /tmp/callback-bench
```

`--checkout /path/to/prebindgen` selects a different source tree. The script
creates an isolated fixture project, builds release Rust with offline Cargo,
compiles the same Kotlin caller, and records raw
logs, environment details and medians in the output directory. Use separate output
directories for comparisons; a default run creates a new temporary directory.

Each of three fresh JVMs warms up ten batches per case and measures nine batches
of 200,000 callbacks. Rust times only repeated calls to an already-registered
callback. Cases deliver one scalar, a borrowed two-field record, and an owning
handle automatically closed by the Kotlin bridge. Conversion, the Kotlin callback
and automatic cleanup are timed; registration and the outer JNI wrapper are not.
These are callback-boundary costs, not network throughput measurements. The
reported `dirty` flag identifies measurements of uncommitted work.

## Comparing two prepared builds

Prepare each checkout in a separate output directory with `run.py`, then compare
those artifacts after all builds have completed:

```sh
python3 examples/bench-callbacks/compare.py \
  --variant before=/tmp/callback-before \
  --variant after=/tmp/callback-after \
  --output /tmp/callback-comparison
```

The comparison runs two complete rotations of the variant order: with two
variants, each runs in four fresh JVMs and goes first twice. An explicit `--jvms`
count must be a multiple of the variant count. Each JVM contributes its median;
the report gives the median and range of those JVM medians, plus every raw batch.
It checks callback result totals, saves failure logs, records artifact hashes,
and rejects files modified during measurement. The output directory must be new.

Prepare both artifacts with the current `run.py`. The comparison requires matching
Rust/Kotlin compilers, JVM, fixture sources, release profiles and recorded
profile environment settings.
The `dirty` flag remains recorded so experiments on uncommitted code are visible.

## Comparing 0.5.1 and develop

Use the runner from this branch for **both** source checkouts. From the repository
root, run these Bash commands with Cargo dependencies cached and Kotlin 2.1.0
and Java on PATH.

```bash
set -e
work=$(mktemp -d)
bench=examples/bench-callbacks
git worktree add --detach "$work/main" 5e149f869710dfb71162c5af854c20e3ccb44cef
git worktree add --detach "$work/develop" 401e308578defd99267f37b518cfccde266dde59
for rev in main develop; do
    python3 "$bench/run.py" --checkout "$work/$rev" --output "$work/build-$rev" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
done
variants=(--variant main="$work/build-main" --variant develop="$work/build-develop"
          --variant mainRepeat="$work/build-main" --variant developRepeat="$work/build-develop")
taskset -c 4,6,8,10 python3 "$bench/compare.py" "${variants[@]}" \
    --output "$work/callbacks" --jvms 4
taskset -c 4,6,8,10 python3 "$bench/compare.py" "${variants[@]}" \
    --output "$work/calls" --jvms 4 --calls --iterations 80000
git worktree remove "$work/main"
git worktree remove "$work/develop"
```

The CPU list selects four distinct physical cores on the measurement host.
Adjust it to suit your host. Each build runs a separate `-Xcheck:jni` JVM
(`check.log`) and a small callback smoke test. Both are excluded from the
comparison. The validation JVM reads 32 owned values inside the callback,
checks that access fails after the bridge closes them and checks that a closed
handler rejects another fire. The benchmark checks each callback batch total
outside the timer and the runner verifies the combined total, including warmup.

With `--calls`, Kotlin times a loop around the generated API, including result
equality checks. Rust returns its input by value. Each batch uses the same
number of input values per case. The scalar and single payload cases make
80,000 calls each. Each list case makes 5,000 calls with 16 distinct payloads
per list. Times are per whole call. Inputs are made once before warmup, and
each output is checked and discarded before the next iteration. Both builds
use the same `Long` scalar and the same Kotlin data class with a `Long`, `Int`,
`Double`, `Boolean` and nullable `String`. Both use Rust `Option<String>` for
the label. This exercises owned values without recreating the historical
storage benchmark's `Option<Box<String>>`, get/put operations or handle lifetime.

[Callback samples](comparison-callbacks.json) and [ordinary call samples](comparison-calls.json)
include build identities, artifact hashes and every batch in process order.
Each group of nine samples per case and variant belongs to one JVM. Each
`Repeat` uses the very same library and jar as its namesake, in a different
position in the rotation. Pool the four JVM medians from each name with its
four repeats to get the eight-process median and range for that build.

### Same-host results

On a Ryzen 7 5800H under Linux x86-64 (WSL2), both clean builds used rustc
1.93.0, Cargo release defaults, Kotlin 2.1.0 and Temurin 17.0.21.1+2 with a
fixed 256 MiB heap. Each fresh JVM warmed up ten batches before measuring
nine. The table shows median ns per operation across eight JVMs per build.
The last column gives the larger absolute shift between the two groups of
four JVMs using identical artifacts on each side.

| Operation | 0.5.1 | Develop snapshot | Time change | Same-build shift |
| --- | ---: | ---: | ---: | ---: |
| Scalar callback | 115.15 | 121.71 | +5.7% | 1.0% |
| Borrowed record callback | 125.30 | 130.34 | +4.0% | 0.8% |
| Owned handle callback | 141.51 | 151.39 | +7.0% | 0.4% |
| Scalar echo | 6.52 | 8.08 | +24.0% | 1.9% |
| Payload, absent label | 136.43 | 130.41 | −4.4% | 2.9% |
| Payload, present label | 719.19 | 732.44 | +1.8% | 1.1% |
| List of 16, absent labels | 2,527.70 | 12,023.82 | +375.7% | 0.9% |
| List of 16, present labels | 10,551.40 | 21,384.31 | +102.7% | 0.3% |

The callback, scalar echo and list slowdowns repeated with disjoint JVM
ranges. The unlabeled payload improved in all eight within-round comparisons,
though the ranges overlap. The labeled payload result is inconclusive given
the small gap, overlapping ranges and one reversal.

The list comparison covers different generated transports behind the same
public operation. In 0.5.1 Kotlin pushes rows into a native vector and folds
the return into a list. Develop snapshots the input into boxed rows and
decodes a bulk byte array on return. The timings include both directions.
See [the measurement task](https://github.com/milyin/prebindgen/issues/990)
for ranges, generated-code observations and limits on attribution.

## Reference measurement

Kotlin 2.1.0, OpenJDK 11.0.29, rustc 1.98.0, Linux, release Rust, fixed
256 MiB JVM heap; three JVMs per variant, with the defaults above. Variants were manually run
in rotating order after all builds completed; `run.py` measures one checkout at
a time. The native artifact for `5e149f869` was built previously; the Kotlin driver
was freshly compiled for all variants.

| Callback payload | `5e149f869` | `94f9eab1b` | `4c3fcd44b` |
| --- | ---: | ---: | ---: |
| One `i64` | 183 ns | 270 ns | 200 ns |
| Borrowed two-field record | 184 ns | 272 ns | 212 ns |
| Owned handle, automatically closed | 220 ns | 508 ns | 231 ns |

The columns identify the measured source commits. `94f9eab1b` has the same
source tree as `02314df44`. The `4c3fcd44b` implementation was measured before
committing the benchmark report. Differences between these measurements are not
attributed to an isolated component.

## Callback runtime inlining measurement

The source change adds inlining hints to callback invocation and local-frame
operations. The compiler can optimize these operations at their call sites;
callback ownership, exception handling and local-reference cleanup are unchanged.

Both prepared builds used rustc 1.98.0, Kotlin 2.1.0, OpenJDK 11.0.29, the release
profile and no profile environment overrides. The baseline is `51f9bfa29`;
`110537870` includes the inlining change. Both source trees were clean at build
time. No builds ran during the comparisons.

```sh
python3 examples/bench-callbacks/compare.py \
  --variant before=/tmp/callback-before \
  --variant after=/tmp/callback-after \
  --output /tmp/callback-inlining-comparison --jvms 8
```

The confirmation used eight fresh JVMs per variant, with ten warmup and nine
measured batches of 200,000 callbacks per case. Each JVM contributes its median;
the table reports the median of those eight JVM medians:

| Callback payload | `51f9bfa29` ns | `110537870` ns | Time reduction |
| --- | ---: | ---: | ---: |
| One `i64` | 204.4 | 191.3 | 6.4% |
| Borrowed two-field record | 213.4 | 187.2 | 12.3% |
| Owned handle, automatically closed | 234.9 | 220.4 | 6.1% |

[inlining-results.json](inlining-results.json) preserves the initial four-JVM run
and the eight-JVM confirmation, including every sample, JVM medians/ranges, build
metadata and artifact hashes. An unusually slow JVM occurred in the initial run;
the confirmation checks whether its result persists with more independent JVMs.
Slow JVMs also occurred in both variants during confirmation, so the outlier was
not confined to the optimized build. Scalar and record median reductions were
approximately 6–7% and 12% in both comparisons; handle estimates varied from 2%
to 6%. JVM ranges overlap in every case. These noisy microbenchmarks do not
establish a network throughput gain.

# Borrowed slice repeat after Kotlin naming changes

**Both 16-row slice calls beat 0.5.1 in both series.** This repeat
compares [current develop](https://github.com/milyin/prebindgen/commit/2ca5efcc26d68cf9845ca841ae59241cfa834500)
and [the PR branch with develop merged in](https://github.com/milyin/prebindgen/commit/7a5d543ba485bc0c62633073a9a1cc4d958a686f)
on a second host. The [earlier measurements](../recovery/README.md)
cover the first host, including the cost of each conversion stage.

| Labels | Series | 0.5.1 ns | Candidate ns | Paired time change vs 0.5.1 |
| --- | ---: | ---: | ---: | ---: |
| Null | 1 | 347.91 | 310.06 | −12.01% [−12.98, −11.11] |
| Null | 2 | 349.52 | 311.42 | −11.78% [−12.33, −10.00] |
| Text | 1 | 7890.99 | 4383.96 | −44.52% [−45.86, −42.71] |
| Text | 2 | 7733.02 | 4313.14 | −44.34% [−45.05, −43.83] |

Unchanged develop took about 35.5 times as long as 0.5.1 with null
labels and 2.9 times as long with text. The [transport comparison](../README.md#what-changed)
explains why boxed fields previously led to per-row object conversion.
The public wrapper still snapshots the list once. Rust decodes the frame
and lends the slice to the [same storage clone](../../../perftest-flat/src/labelled_storage.rs).
The naming merge did not change the generated storage code.

Both launch orders agreed on both slice gains. Using only batches 3–9
gave −11.98% and −11.51% for null, −44.93% and −44.21% for text.
The median absolute change on candidate repeats ranged from 0.90% to
1.40% in this baseline comparison. One text repeat moved 27.84%.

## Other operations

Against unchanged develop, slice time fell 97.56% and 97.53% with null
labels and 80.69% and 80.77% with text. Four controls took longer.

| Control | Candidate vs develop, series 1 / 2 | Candidate vs 0.5.1, series 1 / 2 |
| --- | ---: | ---: |
| take-null | +7.25% / +7.82% | −7.69% / −7.17% |
| get-text | +2.11% / +2.64% | −17.63% / −17.03% |
| vector-text | +3.21% / +2.53% | −65.28% / −65.79% |
| batch-text | +10.86% / +11.43% | −77.54% / −77.60% |

The six remaining controls were unresolved against develop. Only the
two slice setters changed among the 20 generated JNI functions with
`storage` in the symbol. The results include shared runtime changes,
native code layout, JVM warmup and the mixed workload. They cannot
identify a specific cause for the control losses.

All twelve cases beat 0.5.1 on this host under the fixed rule. The
small null item callback gain became unresolved with batches 3–9 alone.
Both takes and that callback were slower than 0.5.1 on the
[first host](../recovery/README.md#other-operations). Keep those findings
separate. Neither host measures the combined effect of other storage PRs.

See the [three full tables and raw samples](tables.md) for paired
intervals, launch orders and repeat variation, including unresolved cases.

## Reproduction

Run from the repository root with CPU 4 free and Cargo dependencies
cached. Use a fresh output directory. We used Linux 7.0.0-56-generic
on a Core i7-7700K, Rust and Cargo 1.93.0, Kotlin 2.1.0, Temurin
17.0.21.1+2 and Python 3.14.9. The [protocol](../../README.md#protocol-fixed-before-timing)
and [caller](../../Bench.kt) are unchanged. Both develop-based builds
already include the retained callbacks.

```bash
set -euo pipefail
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
unset CARGO_TARGET_DIR
bench=examples/bench-jni-storage
mkdir -p target
mkdir target/slice-repeat
out=$(realpath target/slice-repeat)
build() {
    local dir=$out/$1/$2
    mkdir -p "$dir"
    git archive "$3" | tar -xf - -C "$dir"
    cp "$bench/$2.lock.snapshot" "$dir/Cargo.lock"
    (cd "$dir" && cargo build --locked --offline --release -p perftest-kotlin)
}
build original A 5e149f869710dfb71162c5af854c20e3ccb44cef
build original B 2ca5efcc26d68cf9845ca841ae59241cfa834500
build candidate B 7a5d543ba485bc0c62633073a9a1cc4d958a686f
bash "$bench/compile.sh" "$out/original"
sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/candidate/compile.sh"
cp "$bench/Bench.kt" "$out/candidate"
bash "$out/candidate/compile.sh" "$out/candidate"

compare() {
    local dir=$out/matched-$1
    mkdir "$dir"
    ln -s "$out/$2" "$dir/A"
    ln -s "$out/$3" "$dir/B"
    python3 -B "$bench/measure.py" "$dir" | tee "$dir/run.log"
    python3 -B "$bench/summarize.py" "$dir/results.csv"
    python3 -B "$bench/summarize.py" --pairs "$dir/results.csv" > "$dir/pairs"
    python3 -B "$bench/summarize.py" --late "$dir/results.csv" > "$dir/late.md"
}
compare original original/A original/B
compare baseline original/A candidate/B
compare develop original/B candidate/B
```

| Build | bench.jar SHA-256 | libperftest_kotlin.so SHA-256 |
| --- | --- | --- |
| 0.5.1 | `fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` | `631393bbd33bf9d8d15ec920085146b7bc22a16e2e028b770bf97cd1d27871a7` |
| develop | `382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc` | `5ddeef46b66c28377e0cfc4265886fb7803c106afa80b6f0852d0642d6032fa3` |
| candidate | `48a173f111bb76878df15fee0ad28da910d48ec63da5deddfa65e7fe750562d9` | `866e8f6642fd2299d2f513cf73cdf0510734ec6a0fa580beb0d17041650bade9` |

The JARs match the [earlier run](../recovery/README.md#reproduction).
Native hashes differ across hosts. To check for changes from the naming
merge, we built clean archives of the earlier develop
(`2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0`) and earlier candidate
(`b36914151afeba922b5257b2245ad83bf2ceacdc`) in the same respective
locations with the B lock. For each pair, `cmp` on the release library
and `diff -qr` on the perftest-kotlin build output directory found
byte-identical native libraries and generated Rust and Kotlin sources.

## Correctness and owned controls

The merged candidate passed formatting, workspace Clippy with warnings
denied, 837 workspace tests, all 519 generated files and the sanitized
boundary suite. The suite ran the one ignored compiler test, the C
clients and checked JNI. The [storage checks](../../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
cover a single read per element, 5,000 ordered mixed rows, absent and
empty text, Unicode, reuse, clear, malformed text, bad frame lengths,
partial conversion and recovery. The [standalone collection workflow](../../../../.github/workflows/bulk-benchmark-smoke.yml)
also passed its generated-file checks, four checked JVMs and both C
allocation comparisons.

```bash
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
cp examples/bench-jni-storage/B.lock.snapshot Cargo.lock  # fresh checkout
cargo fmt --all -- --check
cargo test --workspace --offline
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo build --offline --workspace
python3 examples/record-generated.py --check
SANITIZE=1 python3 examples/check.py
```

For the [separate owned controls](../README.md#checks-and-owned-controls)
use the commands there with clean checkouts of the three revisions above
and `taskset -c 0,1,2,3` for the rotations on this eight-thread host.
All three checked JVMs passed, and the candidate's separate input check
printed `INPUT OK`. Generated owned fixture sources and the JAR match
between develop and the candidate. The [directions](directions.json)
and [calls](calls.json) files include hashes and all samples. The table
gives medians of six JVM medians in ns per 16 rows. These shorter tests
use different fields and ownership and cannot establish small changes
or predict storage replacement costs.

| Owned case | 0.5.1 | develop | candidate |
| --- | ---: | ---: | ---: |
| batchInNull | 414.63 | 364.68 | 304.25 |
| batchInString | 8429.86 | 2495.52 | 2474.46 |
| batchOutNull | 4402.45 | 969.60 | 742.41 |
| batchOutString | 9394.12 | 3057.10 | 2435.35 |
| batchNull | 4438.91 | 1227.75 | 972.97 |
| batchString | 16087.10 | 5234.71 | 4817.32 |

All six candidate medians were below 0.5.1. JVM medians varied widely.
For example, candidate text input ranged from 2013 to 3863 ns and
develop from 1885 to 3516 ns. The small difference in their medians
leaves the direction against develop inconclusive.

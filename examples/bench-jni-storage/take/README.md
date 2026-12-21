# JNI replacement of one five-field row

[Issue 1119](https://github.com/milyin/prebindgen/issues/1119) concerns
`storagePutByTake` on a live handle. All comparisons time the public
call. Positive paired changes mean the second build took longer.

**The candidate recovered both take cases on this host.** It took
about 23.5 ns without a label and 136 ns with `"hello, payload"`.
The corresponding 0.5.1 times were about 28 and 366 ns. The unchanged
target reproduced both losses in isolation before implementation.

| Comparison | Null take, series 1 / 2 | Text take, series 1 / 2 |
| --- | ---: | ---: |
| [Develop vs 0.5.1](original.csv) | +8.12% / +8.00% | +3.12% / +1.99% |
| [Candidate vs 0.5.1](baseline.csv) | −16.58% / −16.06% | −63.02% / −62.58% |
| [Candidate vs develop](direct.csv) | −22.95% / −22.79% | −63.47% / −63.64% |

The [full tables](tables.md) give paired sign intervals, launch orders
and same-build noise. Against 0.5.1 both single gets, both vector gets,
both batch callbacks and the text item callback retained gains.
Three earlier losses remain. The unlabelled item callback took 13–14%
longer. Slice replacement still cost about 48× as much without labels
and 2.5× as much with text. This base excludes the separate
[slice](https://github.com/milyin/prebindgen/issues/1117) and
[callback](https://github.com/milyin/prebindgen/issues/1118) changes.

## What changes in the call

The Kotlin wrapper still reads the handle and the five fields under
the monitor. Rust validates the pointer, decodes the optional label,
boxes a present string, moves the row into a new one-element vector
and drops the old vector. The [storage operations](../../perftest-flat/src/labelled_storage.rs)
and generated Rust bindings are unchanged from B to D. Shared input
still clones the reconstructed row. A null label skips string decoding
and boxing. Empty text is present.

* The [generator](../../../prebindgen-jni/src/lib.rs) uses the existing
  stateless error receiver for a unit return with one leading exclusive
  handle and only scalar or string arguments after it. Success avoids
  reserving, inspecting and releasing a thread-local return capture.
  The native error callback throws the internal validation exception.
  The public wrapper catches it after releasing the monitor and calls
  the supplied handler. Domain errors, owner transfers, callback results
  and output cleanup retain their existing handling.
* [String input](../../../prebindgen-jni-runtime/src/lib.rs) reuses the
  [collection reader's bootstrap class](../../../prebindgen-jni-runtime/src/sequence.rs).
  jni-rs 0.21.1 normally resolves String, gets the input class and checks
  assignability on every conversion. A non-null reference that passes
  `IsInstanceOf` with the cached String class can go straight to the
  same modified UTF-8 conversion. Null and wrong-class references go
  through the original diagnostic path. This change applies to other
  users of the runtime text reader, including text in boxed slice rows.

## Separating Kotlin and native costs

In a [second caller](#separate-controls) the intermediate configuration
C runs candidate Kotlin with unchanged develop native libraries.

| Change | Null take, series 1 / 2 | Text take, series 1 / 2 |
| --- | ---: | ---: |
| [Kotlin only, C vs B](tables.md#c-vs-b) | −23.49% / −23.12% | −0.68% / −1.14% (unresolved) |
| [Native only, D vs C](tables.md#d-vs-c) | +0.06% / −0.43% (unresolved) | −62.64% / −62.41% |

Removing the capture accounts for the large null improvement with
the same native code. Caching the string class accounts for the large
text improvement with the same jars. Neither step changes replacement
work. These results isolate recoverable costs. Both historical builds
used checked jni-rs string conversion, so this does not explain the
entire original gap.

Shared row input improved against 0.5.1 by 12% without a label and
59% with text, and against develop by 25–26% and 60%. Scalar echo
and the shared scalar read beat 0.5.1 by about 12% and 27%. Against
develop echo gained 7–8% while shared read lost 2.59% and 2.35%
(about 0.2 ns). That shift also appeared in C vs B, even though
the scalar jars and native scalar library in that pair are identical.
The mixed workload can move controls independently of changes in their
own code. Same-build repeat variation reached 163% in one C scalar
pair. See the [supplemental tables](tables.md#supplemental-controls).

In a [post-hoc isolated repeat](tables.md#shared-scalar-alone) the
shared scalar result was unresolved. The changes were +0.06%
[−0.37%, +0.73%] and −0.42% [−0.91%, +1.34%]. This leaves the mixed
result in place and limits its interpretation.

## Other operations against develop

**Two controls slowed with text.** Item callbacks cost 2.23% and
1.94% more. Vector reads cost 2.73% and 1.99% more. Both still beat
0.5.1, by about 5% and 74% respectively. The null single get and
null item callback improved. Slice puts gained about 2.7% without
labels and 23–24% with text. Text single get, null vector get and
both batch callbacks were unresolved. Using only batches 3–9 with
`--late` kept all classifications across the three storage comparisons.

Neither slower control reads incoming Java text or uses the new
write path. The generated Kotlin for these calls is unchanged.
For an instruction check, compare `objdump -d --no-show-raw-insn`
on B and D's storage get and callback JNI entry points, both single
and vector (find the exported symbols with `nm -D`). Removing instruction
addresses, RIP-relative displacements, branch and call targets and
comments gave matching instruction sequences. The entry points moved
by 112 bytes. This check does not cover callee placement, JVM code
generation or interactions between cases. The timings leave the
cause of those losses open. Recheck them on the integrated build.

## Reproduction

Use the [fixed protocol and toolchain](../README.md#protocol-fixed-before-timing)
on a Ryzen 7 5800H under WSL2 (Linux 6.18.58.1 x86-64), CPU 4, with cached Cargo dependencies, Kotlin 2.1.0,
Temurin 17.0.21.1+2, Rust/Cargo 1.93.0 and Python 3.14.9. Run from
the repository root with a fresh output directory and no concurrent
builds or timed jobs.

```sh
bench=examples/bench-jni-storage
bash "$bench/take/run.sh" target/take
for pair in original baseline direct; do
    python3 "$bench/summarize.py" "$bench/take/$pair.csv"
    python3 "$bench/summarize.py" --pairs "$bench/take/$pair.csv"
    python3 "$bench/summarize.py" --late "$bench/take/$pair.csv"
done
python3 "$bench/take/controls.py" "$bench/take/controls.csv"
python3 "$bench/take/shared.py" "$bench/take/shared.csv"
```

[run.sh](run.sh) uses fresh git archives, the A lock for 0.5.1 and
the B lock for both develop and candidate. It builds each with
`cargo build --locked --offline --release -p perftest-kotlin`.
Both newer builds already ship retained handlers. No callback
additions or patches to generated code are needed. The [compile script](../compile.sh)
uses the same [Bench.kt](../Bench.kt) for each side. The [measurement runner](../measure.py)
checks hashes, runs checked JNI before timing, checks counts and sinks,
and keeps all nine batches. The first comparison finished before any
implementation change. Later comparisons reuse its exact A and B files.

| File | First (CSV A) | Second (CSV B) |
| --- | --- | --- |
| [original.csv](original.csv) | A, 0.5.1 | B, develop |
| [baseline.csv](baseline.csv) | A, 0.5.1 | D, candidate |
| [direct.csv](direct.csv) | B, develop | D, candidate |

Each file covers two series of 16 balanced rounds, 128 fresh JVMs and
13,824 batches. See the [full tables](tables.md) for per-series medians,
sign intervals, both launch orders and median (maximum) absolute repeat
variation. Each round averages two log ratios. The interval uses ranks
4 and 13 of the 16 round scores. A direction requires both intervals and
both order medians in both series on the same side of zero. The intervals
assume independent rounds with a common continuous median. They do not
establish equivalence, simultaneous coverage across cases or a release
verdict. Host load, code layout and JVM compilation can move small effects.

### Separate controls

[Controls.kt](Controls.kt) keeps the public take loop and adds
`storagePutByRead`, plain scalar echo and a scalar read through a shared
handle. [Preparation](prepare-controls.sh) adds the [callback fixture](../../bench-callbacks/flat.rs)
for the two scalar controls. It checks the saved offline lock resolutions
for this separate build. Both payload operations make 16,000 calls
per batch with readback outside timing. Each scalar operation checks
160,000 results inside timing. Each JVM runs ten warmups and nine
measured passes with alternating label order.

[controls.py](controls.py) runs two series of 16 rounds alternating
ABCDDCBA and DCBAABCD, reversing the starting order in series two.
C combines D's jars with B's native libraries. The generated Rust is
identical and the error receiver uses the same JNI object parameter
and method descriptor. This is a diagnostic combination only. All
four configurations pass checked JNI before timing. Filtering a
round to each pair gives ABBA or BAAB. The [raw totals](controls.csv)
use the same round estimator as the main study, but launches in a
pair can be separated by other builds. Treat these as separate
measurements because the mix of operations differs.

[Shared.kt](Shared.kt) repeats the shared scalar loop alone. The
[runner](shared.py) uses a single caller and scalar jar, changing only
the scalar library. It applies the original B/D balanced schedule
(two series of 16 rounds), JVM settings, checked JNI preflight, ten
warmups and nine batches of 160,000 calls. [Raw totals](shared.csv)
include both repeats and both orders.

## Verification

* `cargo test --offline -p prebindgen-jni -p prebindgen-jni-runtime`
  passed 394 tests including doctests. The new generator test checks
  the stateless write, locking, domain errors and owner transfers.
* `python3 examples/record-generated.py --check` matched all 519 files.
  `SANITIZE=1 python3 examples/check.py` passed the C clients under
  ASan/UBSan and the JVM clients under checked JNI. The boundary tests
  intentionally exercise panics, malformed inputs and callback failures.
  No checked-JNI warnings appeared.
* The [five-field smoke test](../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
  reuses each row, checks repeated reads and replacement, and covers null,
  empty, ASCII, accented, embedded NUL and supplementary characters. Closed
  and transferred wrappers are rejected. The handler checks that the
  monitor is free and reenters the write with the live owner. The next
  write and read succeed. Shared input still rejects the stale handle.
  These checks exercise cleanup and observable state without counting
  native allocations.

## Revisions and SHA-256

| Build | Source |
| --- | --- |
| A | [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef) |
| B | [develop](https://github.com/milyin/prebindgen/commit/2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0) |
| D | [candidate](https://github.com/milyin/prebindgen/commit/5839f3b41a246232b2253e598e44fb0c4bbd393c) |

The storage runs use `bench.jar` and `libperftest_kotlin.so` only.
The other files are additional controls. C uses D jars and B libraries.
The three supplemental `libcallback_bench.so` files embed build paths.
Their hashes identify the measured files and can change when rebuilt
in a different directory with the same locks, generated Rust and jars.

```
fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe  A/bench.jar
4aed688e713be7c8141882a176f0673c7e2df2eeb56827a5df4fc9037e76845a  A/target/release/libperftest_kotlin.so
1f53fefef1a78dc9541c774dbbea6a35e2bbf7e3070e38fd39256a7d37adfd00  A/controls.jar
3280ea341be514d88deaff9d3fb63a5d69e38937df428a23aaeb4603030cbd0f  A/scalar/bench.jar
250df628eddd5aeae276580c00695286718afb6be3dd38a6a6a2d54fe3a1f782  A/scalar/target/release/libcallback_bench.so
382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc  B/bench.jar
c76e27315af76c594d80e6812583d5968bc7531a42e6db78c1ee8569bcecb2bd  B/target/release/libperftest_kotlin.so
9214a50a592beebcd46cc3105ea718ccb07726aefcdffe0d87941afde2b4b124  B/controls.jar
7742ed8f6bc04387895acf907914d3f1e797c6988081ba20cd16fc890e9ce9f4  B/scalar/bench.jar
8259c230484fd72a2457692b484c0032ab7a3b7e0472809fb6ac6b581cf2a242  B/scalar/target/release/libcallback_bench.so
23974491040043445ef8224222248715a669c23879730e81e1d9160af9516344  D/bench.jar
5c232c332523406aeb86d7e5ee0e34df053f3349470d5d92b3aaa32170fe2ab6  D/target/release/libperftest_kotlin.so
9214a50a592beebcd46cc3105ea718ccb07726aefcdffe0d87941afde2b4b124  D/controls.jar
7742ed8f6bc04387895acf907914d3f1e797c6988081ba20cd16fc890e9ce9f4  D/scalar/bench.jar
445acbefe73ce30acfdb6e94e5e875b40aca2854debdd43766ef96416071aae5  D/scalar/target/release/libcallback_bench.so
eddcefa37c74d1906e9dcbf68ed1413acd6433553ce5c09064af4fd4f7d6db6b  shared.jar
```

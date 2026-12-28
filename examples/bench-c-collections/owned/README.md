# C storage reads and transfers with boxed labels

A C caller used to pay for another box on every labelled read or
transfer through the explicit projection. The owned record keeps the
box. A single labelled get went from 3 allocations and 61 bytes to
2 and 37. Taking a fresh labelled row went from 4 and 101 to 3 and 77.
Both match 0.5.1. A 16-row get also saves one 640-byte block against
0.5.1, with or without labels.

Neither window showed a repeatable slowdown against 0.5.1 for get,
vector get or take. We repeated the experiment after the other checks
finished. Only 34 of 2,496 samples in the repeat spent less than 95% of
elapsed time on CPU. Same-build variation was still high. In particular,
the labelled 16-row result was only 2.6% faster by paired median with
46.0% noise. Small losses remain possible.

- **Single get.** The unhinted record alone left an unlabelled get
  45.9% slower than 0.5.1 in the repeat, slower in every pair. Adding
  the two getter inline hints reduced that case by 65.8% and 71.0%
  against the unhinted build across the two windows. The repeat also
  cleared the noise threshold against 0.5.1. The labelled single get
  moved from +42.7% for projection to −10.3% for the final build against
  0.5.1 in the repeat. Its remaining difference was unresolved.
- **Unlabelled 16-row get.** Projection took 91.1% longer than 0.5.1
  in the repeat. The owned version beat projection in all 24 pairs
  (−51.7%, just beyond 51.3% noise). The −9.7% change against 0.5.1
  was unresolved. Both modern builds allocated one block.
- **Residual slice cost.** Reconstructing 16 inputs remained slower
  than 0.5.1 in every pair in both windows. The labelled case still
  costs 32 extra allocations and 592 extra bytes. This is the separate
  [slice input task](https://github.com/milyin/prebindgen/issues/1011).
  Neither the slice nor scalar control showed a repeatable slowdown
  against projection. Even unchanged operations can move with code
  placement and host load.

## Repeat on the same binaries

Times are median wall-clock ns per operation, including cleanup. The vector and
slice entries are per batch. A plus means a 13-byte label on every row,
a minus means none. Both empty configurations have zero labels. The
paired quartiles, noise and direction count here compare the final owned
build with 0.5.1. The [full summary](repeat/results/summary.json) includes
all six pairs and within-build spreads.

| Operation, rows | 0.5.1 | Projection | Unhinted | Owned | Paired change Q1 / median / Q3 (%) | Noise p90 (%) | Agree / 24 | Owned vs 0.5.1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| control | 1.73 | 1.33 | 1.42 | 1.45 | -24.9 / -18.0 / -5.8 | 29.9 | 21 | unresolved |
| take 1 − | 18.80 | 18.86 | 17.75 | 16.53 | -25.0 / -19.9 / -11.7 | 38.9 | 21 | unresolved |
| take 1 + | 55.57 | 57.68 | 42.18 | 37.24 | -36.1 / -29.6 / -24.7 | 45.2 | 24 | unresolved |
| get 1 − | 8.24 | 11.76 | 11.61 | 3.48 | -61.3 / -58.8 / -50.1 | 28.8 | 24 | faster |
| get 1 + | 28.66 | 41.58 | 32.41 | 25.42 | -16.1 / -10.3 / -2.0 | 50.8 | 19 | unresolved |
| slice 0 − | 11.38 | 13.51 | 13.72 | 11.33 | -3.6 / +0.7 / +2.6 | 21.4 | 13 | unresolved |
| slice 0 + | 11.03 | 14.44 | 13.88 | 10.99 | -2.7 / +1.4 / +4.1 | 18.1 | 15 | unresolved |
| slice 16 − | 71.21 | 176.92 | 172.84 | 170.84 | +113.3 / +130.0 / +158.2 | 34.0 | 24 | slower |
| slice 16 + | 818.84 | 2061.79 | 2013.00 | 2144.51 | +138.6 / +152.6 / +183.5 | 47.4 | 24 | slower |
| vector 0 − | 4.39 | 4.54 | 4.80 | 2.42 | -41.8 / -39.4 / -36.0 | 41.2 | 24 | unresolved |
| vector 0 + | 4.18 | 4.14 | 4.80 | 2.43 | -50.1 / -42.1 / -32.0 | 43.4 | 24 | unresolved |
| vector 16 − | 84.79 | 165.38 | 74.49 | 80.22 | -18.6 / -9.7 / -0.4 | 51.3 | 19 | unresolved |
| vector 16 + | 887.11 | 1189.82 | 950.16 | 882.42 | -11.0 / -2.6 / +6.0 | 46.0 | 15 | unresolved |

## Separate allocator runs

Each entry is allocations / requested bytes per call. Every allocation
had a corresponding free in steady state. No reallocations occurred.
Both owned builds had identical counts. Empty results, empty slice puts
and the scalar were all zero.

| Operation, rows | 0.5.1 | Projection | Owned |
| --- | ---: | ---: | ---: |
| take 1 − | 1 / 40 | 1 / 40 | 1 / 40 |
| take 1 + | 3 / 77 | 4 / 101 | 3 / 77 |
| get 1 − | 0 / 0 | 0 / 0 | 0 / 0 |
| get 1 + | 2 / 37 | 3 / 61 | 2 / 37 |
| slice 16 − | 1 / 640 | 1 / 640 | 1 / 640 |
| slice 16 + | 33 / 1232 | 65 / 1824 | 65 / 1824 |
| vector 16 − | 2 / 1280 | 1 / 640 | 1 / 640 |
| vector 16 + | 34 / 1872 | 49 / 1616 | 33 / 1232 |

## First timing window

This run overlapped other checks on the host. It had 928 of 2,496
samples with thread CPU time below 95% of elapsed time. All samples
are retained. The same-build noise prevented a firm conclusion on
get and take latency. The [first summary](results/summary.json) gives
all six pairs. The table shows paired changes against 0.5.1 and the
effect of adding the two inline hints.

| Operation, rows | Owned vs 0.5.1 Q1 / median / Q3 (%) | Noise p90 (%) | Agree / 24 | Owned vs unhinted median (%) | Noise p90 (%) | Agree / 24 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| control | -26.0 / -21.4 / -10.6 | 60.9 | 22 | -3.9 | 42.9 | 14 |
| take 1 − | -20.8 / -5.3 / +7.1 | 73.4 | 15 | +1.7 | 88.8 | 13 |
| take 1 + | -30.1 / -20.1 / -10.5 | 129.5 | 20 | +3.9 | 95.2 | 15 |
| get 1 − | -60.0 / -51.3 / -41.8 | 71.5 | 24 | -65.8 | 62.7 | 24 |
| get 1 + | -20.1 / -11.5 / +0.9 | 48.3 | 18 | -19.6 | 60.4 | 21 |
| slice 0 − | -10.5 / +1.4 / +11.6 | 73.4 | 13 | -20.9 | 61.3 | 23 |
| slice 0 + | -5.5 / -0.3 / +9.2 | 50.0 | 12 | -19.1 | 40.4 | 21 |
| slice 16 − | +104.9 / +139.4 / +176.0 | 113.2 | 24 | -2.4 | 96.5 | 16 |
| slice 16 + | +120.6 / +151.7 / +216.8 | 61.3 | 24 | +0.0 | 67.2 | 12 |
| vector 0 − | -43.6 / -37.3 / -26.0 | 70.2 | 24 | -47.6 | 57.5 | 24 |
| vector 0 + | -41.9 / -34.7 / -27.1 | 81.3 | 22 | -48.2 | 82.9 | 24 |
| vector 16 − | -39.0 / -15.5 / -4.7 | 69.0 | 18 | +3.1 | 72.1 | 14 |
| vector 16 + | -19.1 / -5.7 / +10.5 | 58.0 | 17 | -0.9 | 79.5 | 13 |

## What changed

The [fixture](https://github.com/milyin/prebindgen/tree/30f1cc1ad73b4ff6a7c5410b216f4746a16cf812/examples/bench-c-collections/owned)
uses the [storage workload](../storage/flat.rs) on four builds.

- **0.5.1** uses the clean release tree at `5e149f869710dfb71162c5af854c20e3ccb44cef`,
  its own generator, runtime and [legacy declarations](../storage/legacy.rs).
- **Projection** uses integrated `develop` at `a44c87f10568f731a7ca24f9f9676d8ef0788550`
  with [explicit conversions](../storage/develop.rs). The generated
  wrappers call `unpack` and `take`. Each present label loses its box
  and needs another one at the boundary.
- **Unhinted** uses that same generator and runtime with the [record
  declarations](bindings.rs). The single result owns its box. The batch
  owns the cloned vector and lends its elements to C. Its typed drop
  releases all elements and the block. The [caller changes](driver.patch)
  retain the ID sum and the old conditional cleanup for single rows.
- **Owned** adds the [shipped getters’](../../perftest-flat/src/labelled_storage.rs)
  two `#[inline]` hints to the unhinted build. Both use byte-identical
  generated headers, Rust wrappers and C clients. The compiler can now
  see the clone inside the adapter. The hints do not require inlining.

All three modern builds retain the declared `borrow` constructor for slice
reconstruction to isolate the other operations. The shipped example uses
its existing direct slice loan. None of the drivers reinterpret projected
rows. All builds replace storage on put and clone on get. The timed take
includes constructing a new label when requested and destroying the old
stored row. Checks for presence, order, fields and string contents run
outside the timer. The [shipped C client](../../perftest-c/c/owned_storage.h)
also holds simultaneous mixed results through storage destruction.

## Reproduce or audit

Use x86-64 glibc Linux with both revisions in Git, cached Cargo
dependencies for both lock snapshots, GCC, GNU patch, Valgrind and
ASan/UBSan. Use an empty output directory and choose an available CPU.
The first command audits the committed data without building.

```sh
python3 -B examples/bench-c-collections/owned/repeat.py
python3 -B examples/bench-c-collections/owned/measure.py target/owned-run --cpu 3
python3 -B examples/bench-c-collections/owned/repeat.py target/owned-run
```

[Provenance](results/provenance.json) records the artifact and input
hashes, host and commands. The modern fixture omits the unrelated
`cov_helpers` manifest dependency because its domain types are absent
from the isolated storage source. The runner checks the adjusted lock
and manifest hashes. Cargo builds both generator and library at release
optimization level 3. C uses `-O3 -fno-plt` with assertions enabled.
Each time client runs under Valgrind and each sanitizer build runs its
verification mode before sampling. The separate [count clients](results/counts.csv)
use glibc interception over 1,000 calls twice per case and build.

Each window has 2,496 samples ([first](results/samples.csv), [repeat](repeat/results/samples.csv)). Both use the existing
[comparison schedule](../slice/compare.py) on one logical CPU. Each of
24 rounds shuffles the cases and uses one permutation of builds followed
by its reverse. Every process warms up and calibrates for at least 18 ms.
The paired change uses each round's two-sample medians. A change must
agree in at least 21 rounds and exceed the pooled 90th percentile of
absolute same-build percentage changes. The test measures repeatability
on this shared host. An unresolved difference does not establish parity.

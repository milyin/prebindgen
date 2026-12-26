# C storage across releases

This compares the generated C boundaries for [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and [develop](https://github.com/milyin/prebindgen/tree/da931f3dbf041cfa6f9765da19aa9863a4a55323)
for [issue 989](https://github.com/milyin/prebindgen/issues/989). The initial develop
snapshot `401e308578defd99267f37b518cfccde266dde59` differs from the measured
target only in documentation, the independent adapter example and example checks.

For the subsequent [retained callback comparison](callbacks/README.md), the
shipped C fixture now has a separate five-field record. Those measurements
cover dispatch only. The put/get evidence below uses the original fixture.

## Measurements on 19 December 2026

**Start with slice reconstruction.** All 16 rounds showed slower slice puts,
vector gets and single gets on develop. A 16-row put took about 4× as long
without labels and 2.2× with them by paired change. Reconstructing the input
doubled allocations and bytes in both cases. With labels, this was the
largest absolute increase, about 575 ns per batch between medians.

Returning 16 unlabelled rows slowed down even with unchanged allocations.
For labelled results the consuming projection and fresh opaque handles cost
one additional 24-byte allocation per row, also visible on single gets.
Empty put and get batches still allocate nothing and cost about 3.5 ns
and 1 ns more respectively.

Neither take result cleared its same-build noise threshold. Unlabelled
take was faster in all 16 rounds (paired median −7.8%, noise 8.2%).
Labelled take added one 24-byte allocation and measured +4.1% (noise 5.9%).
The scalar control stayed within noise. No speedup met both criteria.
All cases completed on a Ryzen 7 5800H under WSL2. Host scheduling and
binary placement can affect small differences even with CPU pinning.

Wall latency is median ns per **call**. Change is the median of within-round
percentages. The noise column is the same-build threshold. Asterisks mark
changes that pass both repeatability checks below. Each allocation column
gives calls to the allocator / bytes requested per operation. All 52 count
samples agreed across repeats, with zero reallocations and balanced frees.

| Operation | Rows | Label | 0.5.1 ns | Develop ns | Change | Noise | 0.5.1 alloc / B | Develop alloc / B |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| `control` | — | — | 1.94 | 1.95 | +0.2% | 2.0% | 0 / 0 | 0 / 0 |
| `storage_put_by_take` | 1 | absent | 22.35 | 20.55 | -7.8% | 8.2% | 1 / 40 | 1 / 40 |
| `storage_put_by_take` | 1 | present | 54.04 | 56.21 | +4.1% | 5.9% | 3 / 77 | 4 / 101 |
| `storage_get` | 1 | absent | 9.29 | 12.58 | +26.6%\* | 19.8% | 0 / 0 | 0 / 0 |
| `storage_get` | 1 | present | 30.30 | 44.55 | +46.7%\* | 12.7% | 2 / 37 | 3 / 61 |
| `storage_put_slice` | 0 | absent | 9.12 | 12.59 | +38.1%\* | 2.7% | 0 / 0 | 0 / 0 |
| `storage_put_slice` | 0 | present | 9.09 | 12.63 | +38.9%\* | 2.7% | 0 / 0 | 0 / 0 |
| `storage_put_slice` | 16 | absent | 46.81 | 176.92 | +302.7%\* | 19.0% | 1 / 640 | 2 / 1280 |
| `storage_put_slice` | 16 | present | 471.39 | 1046.72 | +121.4%\* | 4.9% | 33 / 1232 | 66 / 2464 |
| `storage_get_vec` | 0 | absent | 4.41 | 5.41 | +21.9%\* | 3.8% | 0 / 0 | 0 / 0 |
| `storage_get_vec` | 0 | present | 4.41 | 5.38 | +22.1%\* | 3.8% | 0 / 0 | 0 / 0 |
| `storage_get_vec` | 16 | absent | 77.52 | 208.85 | +148.7%\* | 21.4% | 2 / 1280 | 2 / 1280 |
| `storage_get_vec` | 16 | present | 526.45 | 836.28 | +57.6%\* | 6.9% | 34 / 1872 | 50 / 2256 |

## Reproduce

Use x86-64 glibc Linux, Git with both commits available, tar, Python 3.9+,
Rust/Cargo, a GNU C11 compiler as `cc`, and Valgrind. Choose an allowed CPU
(`taskset -pc $$`). From the repository root, the recorded invocation was

```sh
out=$(mktemp -d)
CARGO_BUILD_JOBS=5 python3 examples/bench-c-collections/storage/run.py "$out" --offline --cpu 6
```

To check the committed evidence without a build, run
`python3 -B examples/bench-c-collections/storage/verify.py`. It checks fixture
hashes, profiles, complete sample and count grids, ordering, checksums and
exact reproduction of the summary.

Omit `--offline` to populate Cargo's cache. Use a fresh output directory each
time. For a smoke run add `--rounds 2 --ms 1`. To test a future change add
`--develop <commit>` with a locally available revision compatible with the
develop declarations and lock. A build, linkage, validation or count failure
leaves the comparison unresolved. Only use a complete run with a summary.

The runner exports two clean Git trees. In each disposable tree it substitutes
the benchmark flat source, build script and include-only library in the perftest
crates. It keeps each revision's generator, runtime and manifests and supplies
its own lock snapshot. Both Cargo release builds run with build dependency
optimization set to 3. The runner checks Cargo's generator and cdylib profiles.
Each ABI gets its own C executable from [one driver](driver.c) compiled with
the same flags against its freshly generated header. As in the parent benchmark,
`dladdr` checks the loaded library and the runner verifies frozen hashes after
measurement. The build trees and generated sources stay in the output directory.

## Equivalence and costs

[flat.rs](flat.rs) supplies the original 40-byte payload including
`Option<Box<String>>` and identical storage operations. The checked-in develop
perftest omits this field. The benchmark captures the structure directly for
0.5.1 and uses a type alias plus [constructors and a consuming projection](develop-flat.rs)
for develop, whose generator rejects the direct boxed field. Both expose a
nullable owned label handle in results. The C driver uses distinct IDs,
sequences, doubles, alternating flags and either no label or a 13-byte string
such as `hello, row 03`.

- Take includes making a fresh label through the generated string constructor
  on every labelled call, moving the payload in and dropping the old batch.
  The old ABI accepts a C string and clears the moved pointer. Develop takes
  UTF-8 bytes with a length, consumes the handle by value and boxes the moved
  String in the payload. There is no second caller drop.
- Slice puts reuse prepared C rows and borrowed labels. Both store a clone.
  The legacy ABI borrows the array directly. Develop builds a temporary vector
  and clones borrowed labels into it before calling the same Rust function.
  This preserves caller ownership. Input preparation and final disposal are
  outside both measurement windows.
- Gets clone from seeded storage. C sums returned IDs, releases each present
  label and frees the vector's row block through the library. Legacy uses
  `payload_drop` and `perftest_free`. Develop moves Strings out of their boxes
  into opaque handles, then C uses the label destructor and typed row freer.
  Empty storage returns None, so C reads no outputs and frees no rows.
- The scalar returns a black-boxed integer across the generated boundary.
  Zero-row label variants are identical workloads with no label to construct.

The untimed checks verify every field, label contents, row order, count, both
presence flags, clearing a populated storage, legacy move invalidation and
borrowed labels surviving repeated calls. They release inputs before rereading
storage and check independent single and batch outputs. Valgrind runs these
checks on each timing executable. Every measured process also checks sums and
final storage outside the measurement window.

## Sampling and interpretation

[Native counts](results/counts.csv) come from two separate processes per build
and case, each bracketing 1,000 calls after 100 warmups. The [counter](counter.c)
links only into counting executables. It intercepts glibc malloc, calloc, realloc
and free, covering Rust's system allocations for these alignments and the old
generator's direct malloc of the returned array. The runner checks the latter
against the two 640-byte allocations for 16 unlabelled rows. Bytes mean requested
bytes, including the new size on realloc. They exclude allocator overhead. Both
repeats must agree and allocations and frees must balance in steady state.

[Wall and thread CPU samples](results/samples.csv) come from fresh processes
pinned to one logical CPU. Each process warms 100 calls and doubles the loop
until it takes at least 9 ms, then measures twice that many calls once. Each of
16 rounds shuffles all 13 cases and runs each in ABBA order on even rounds and
BAAB on odd rounds (A is legacy). Slots record execution order. All samples
are retained. The [summary](results/summary.json) uses inclusive quartiles
(Q1, median, Q3) of wall ns per call for each build. It also reports

- the paired change in each round, 100 × (mean develop / mean legacy − 1),
  summarized across rounds
- the absolute percentage difference between the second and first run of
  **the same binary** in each round, pooled across both builds (32 controls
  per case)
- a repeatability flag requiring the paired median to exceed the 90th
  percentile of that case's absolute controls in magnitude, and at least
  14 of 16 rounds to agree on direction.

This is a screening rule for these builds and this host. Timing includes
caller work, conversion, storage and required cleanup. It cannot isolate
generator overhead from ABI choices or establish application throughput.
See [build provenance](results/provenance.json) for toolchains, profiles,
revisions, fixture hashes and artifact identities.

# C storage in the shipped library

A C caller can write 16 rows and read them back using one build of
`perftest-c`. The [direct](../direct/README.md) and [owned](../owned/README.md)
experiments each changed one side of that operation. With both paths in
the shipped library, a labelled write still takes 33 allocations and a
labelled read takes 33, down from 34 in 0.5.1. The read includes visiting
every row and releasing the result.

The [repeated transfer comparison](take/README.md) measures the caller
that reused 0.5.1's scalar fields between takes. The take results below
rebuild a fresh row and check its source label on both releases.

The [owned-read comparison](reads/README.md) measures the original
0.5.1 caller and the documented migration. Both release every successful
single result, even when its label is null. It also reruns the conditional
cleanup below with matching inputs.

The [16-row write comparison](puts/links/README.md) reproduces a
slowdown and a gain on ordinary links of the same two releases.
Both directions occurred with the same upstream Rust distribution.
The [integrated recheck](puts/links/upgrade/heap/inline/integrated/README.md)
uses a [checked lock](puts/links/upgrade/heap/inline/integrated/method.md#resolve-and-build)
after the Kotlin build added a dependency on syn. It compares both the
reused heap array and the embedded array against 0.5.1.

The separate [single-row comparison](slots/README.md) measures shared
writes, updates and both output slots. Three write cases took longer on
integrated develop, with no added allocations.

The [ID-only callback comparison](ids/README.md) restores the 0.5.1
subscriber that sums IDs 0 through 15 to 120 even with text on every row.
All four comparisons remain unresolved. The callback timings below
include label lengths and positional weights.
The [same-library comparison](batches/README.md) runs both 16-row
subscribers against one pair of shipped builds. The [subtotal
experiment](subtotal/README.md) tests one sum update per weighted
batch at the normal and both matched callback positions.

## What changed

**In the original three windows, no storage case added allocations or
cleared the slowdown rule.** Small
write losses remain plausible. The [paired tables](timings.md) show each
case in the 18 ms, 100 ms and second 18 ms windows, in that order. Sibling
activity rose to 14.53% during the longer storage window. We kept it
and repeated the full comparison when the core was quieter.

- **Unlabelled 16-row writes** took 4.75%, 4.50% and 4.68% longer. Both
  orders agree in every window, with 42 of 48 rounds slower. Even the
  lowest same-build p90 was 8.31%. A [quieter follow-up](puts/README.md)
  found slowdowns of 4.65% and 4.76%, both above noise.
  Empty puts also tended slower under both settings, by
  2.22–3.15% (about 0.2 ns), below noise in every window.
- **Labelled 16-row writes** changed by −0.56%, +1.07% and −0.45%.
  Labelled vector reads changed by −5.33%, −5.23% and −5.20%. Neither
  resolved. Labelled single gets also remained within noise.
- **Unlabelled reads** improved in every round. The single get was
  57–61% faster and the 16-row vector was 26–27% faster. These figures
  apply to loops that skipped both single drops and all 16 legacy row
  drops on null. The modern vector always had one batch drop. Both
  empty vector controls also improved in all windows.
- **Take** was faster with and without labels by median time. Only
  the final window resolved the unlabelled change. Both shorter windows
  resolved the labelled gain. The longer window left both open.
- **The unlabelled batch callback was the only repeatable loss.** It
  was 15.56%, 16.33% and 17.81% slower, with all 48 rounds slower
  across both launch orders. Labelled batch dispatch was 20–21% faster
  in all three windows. Neither individual item comparison resolved.

The batch callback starts at offset 48 within a 64-byte line on 0.5.1
and offset 0 on develop. [Earlier placement tests](../storage/callbacks/isolation/README.md)
reversed the direction by swapping offsets. Keep tracking this complete
caller workload separately. These measurements cannot isolate dispatch,
compiler layout or the underlying hardware effect. Unresolved differences
do not establish parity.

## Caller and ownership

The [driver](driver.c) uses the matching header on each side. In 0.5.1
the caller uses `storage_put_slice(s, rows, n)` and
`storage_get_vec(s, &out, &len)`, releases any owned labels with
`payload_drop(&out[i])` and frees the block with `perftest_free(out)`.
The corresponding calls on develop use a borrowed input and one owned
output. The output slot must be vacant.

```c
labelled_storage_put_slice(s, (labelled_payload_slice_view){rows, n});
labelled_batch batch;
if (labelled_storage_get_vec(s, &batch)) {
    labelled_payload_slice_view v = labelled_batch_view(&batch);
    for (size_t i = 0; i < v.len; ++i) sum += v.data[i].id;
    labelled_drop_batch(&batch);
}
```

As in the [shipped client](../../perftest-c/c/owned_storage.h), each
present input label must be a unique Rust owner. Keep the array and
its fields live and stable for the loan. The caller retains those owners.
The output view and all its labels borrow from the batch. Never release
the view or its rows separately. Empty storage returns absence.

The untimed checks use different label lengths per index, verify all
scalar fields, label presence and byte length, and check that take
clears the source label. The public string API exposes length only.
After releasing the input, the driver gets a single row and two batches,
destroys storage, checks distinct blocks and label pointers, drops the
first batch, checks and drops the single row and then checks and drops
the second batch. Empty writes also clear nonempty storage.

## Allocation cost

Each cell gives **allocations / requested bytes** per call. Frees equal
allocations in every cell. Reallocations were zero. The same counts
recurred in two processes per build in each of three windows.

| Call | No label, 0.5.1 | No label, develop | Label, 0.5.1 | Label, develop |
|---|---:|---:|---:|---:|
| Take one | 1 / 40 | 1 / 40 | 3 / 77 | 3 / 77 |
| Get one | 0 / 0 | 0 / 0 | 2 / 37 | 2 / 37 |
| Put empty slice | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Put 16 | 1 / 640 | 1 / 640 | 33 / 1232 | 33 / 1232 |
| Get empty vector | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Get 16 | 2 / 1280 | 1 / 640 | 34 / 1872 | 33 / 1232 |
| Item callback | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Batch callback | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

The separate [glibc counter](../storage/counter.c) measures 1,000 calls
after warmup. The timed programs omit it. The legacy unlabelled vector
probe checks interception of both 640-byte blocks. The callback counter
runs a separate positive probe with an owned string before counting dispatch.

## Timing protocol

The [sampler](../storage/run.py) runs 16 rounds per group per window.
It shuffles cases within each round with seed 989, alternating ABBA and
BAAB, with two launches of each identical executable. A is
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [integrated develop](https://github.com/milyin/prebindgen/tree/fbcadc373d4d01418d48952cf1cc1fa86deec83f).
All windows reuse the same binaries. Targets are nominal. After 100
warmups, each process doubles calls until reaching half the target, then
times twice that many calls. Each process checks the loaded library and
the expected checksum.

- Take includes making a fresh row with an optional 13-byte string, the
  transfer and the source-label check. Get includes reading the ID and
  dropping a present label with the record destructor.
- Put reuses caller-owned input. Both put and take replace a previously
  seeded value of the same size. Vector get sums all IDs and includes
  cleanup as above. Empty cases retain both label settings as duplicate
  controls since there is no label in zero rows. Seeding, final checks
  and storage teardown stay outside the measured interval.
- The [unchanged callback client](../storage/callbacks/dispatch.c) runs
  separately on the same library for each revision. It reads IDs and
  label lengths, checks one delivery per call and one context drop.
  Registration and teardown are untimed.

Per round, divide the mean of B's two wall times per call by the mean
of A's two, subtract one and multiply by 100. The
[existing rule](../storage/callbacks/recheck/README.md#how-to-read-the-measurements)
flags a window if at least 14 of 16 changes agree with the median's
sign and its magnitude exceeds the inclusive p90 of 32 same-build
differences (100 × |second / first − 1|). A loss across windows is a
follow-up candidate. Failure to clear this rule leaves the difference
unresolved. This is a noise diagnostic without a confidence bound.

## Build and verification

[Provenance](results/provenance.json) records revisions, tools, profiles,
SHA-256 hashes, addresses, memory checks, timestamps and load. Both
release builds use the [callback builder](../storage/callbacks/compare.py)
on clean Git archives, default features and locked dependencies. The
modern [lock snapshot](../../bench-jni-storage/B.lock.snapshot) needs
one additional local dependency of `example-cbindgen` on
`prebindgen-declarations`. All package versions stay fixed. No fixture
replaces the flat source, builder or generated code.

Each release build uses three jobs and the same Cargo command.

```sh
cargo build --release --locked -p perftest-c \
    --config profile.release.build-override.opt-level=3 \
    --message-format=json-render-diagnostics --offline
```

Both builds use Rust and Cargo 1.93.1 on x86-64 Linux, GCC 15.2 and
glibc 2.43. Both library and generator use opt-level 3 without debug
assertions. C uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`.
The runner compares generated headers and Rust wrappers with Git,
checks the [direct slice and owned result conversions](../../perftest-c/generated/labelled.rs)
and counts one [take registration](../../perftest-c/build.rs). It
checks artifact identities before and after each series. Local build
paths can affect executable hashes through assertion strings.

C ASan/UBSan with leak detection passed against the release Rust
libraries. The Rust code was uninstrumented. Valgrind 3.26.0 separately
reported zero errors and balanced whole-process allocations and frees.
Storage used 487 on A and 467 on B. The callback control used 89 and 85.

## Reproduce

From the repository root with both pinned commits available locally,
replay all six raw grids, including checksums, order, counts, arithmetic
and summaries. The earlier comparisons remain independent.

```sh
bench=examples/bench-c-collections
python3 -B "$bench/direct/repeat.py"
python3 -B "$bench/owned/repeat.py"
python3 -B "$bench/storage/callbacks/recheck.py"
python3 -B "$bench/shipped/repeat.py"
```

For fresh results use x86-64 glibc Linux with Git, tar, Python 3, Rust,
GCC with sanitizers, binutils and Valgrind. Omit `--offline` if the
locked crates still need downloading. Keep the same tools and environment
throughout. Pick an allowed quiet CPU after the builds finish
and check its sibling too.

```sh
bench=examples/bench-c-collections
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$bench/shipped/measure.py" --build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
python3 -B "$bench/shipped/measure.py" --measure "$out" --cpu 2
# When the sibling is quiet again, repeat at 18 ms without rebuilding.
python3 -B "$bench/shipped/repeat.py" --measure "$out" --cpu 2
```

The measurement command checks both clients, measures, then replays
`$out/results`. The repeat verifies the same artifact hashes and counts
and writes `$out/repeat/results`. Timing comparisons apply to these builds and this
host. Keep generator changes and release decisions separate from
[this measurement](https://github.com/milyin/prebindgen/issues/1176).

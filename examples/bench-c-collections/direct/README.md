# Borrowing C storage records directly

C callers that own their rows can lend the entire batch to Rust for one call.
With explicit reconstruction, a put of 16 labelled rows clones and boxes each
label before storage makes its own copy. A direct put skips those 32 allocations
and leaves all 16 labels with the caller. Storage still clones the batch and
drops its previous contents, even when the new batch is empty.

## Migrating a caller

The [0.5.1 declaration](../storage/legacy.rs) selected
`repr_c_struct(pq!(Payload)).assume_c_field_validity()`. Its C caller passed
the data and length separately.

```c
payload_t rows[] = {{7, -3, 0.25, true, string_new("first")}};
storage_put_slice(s, rows, 1);
payload_drop(&rows[0]);
```

With the [current declaration](bindings.rs), capture the actual
`#[repr(C)]` struct with `#[prebindgen]`. Register the pointee as `String`
throughout, including the string factory. The generated handle owns one
boxed Rust string. Use the same source function
`storage_put_slice(s: &mut Storage, payloads: &[Payload])`.

```rust
.opaque_ptr("label", pq!(String))
.repr_c_struct("payload", pq!(Payload))
.function(fun!(storage_put_slice))
.panic()
```

Use the header generated with this library. Pass the storage pointer
and a view containing the original array address and length.
The [compiled client](loans.c) also checks mixed labels and repeated loans.

```c
const uint8_t bytes[] = "first";
bench_buffer text = {bytes, sizeof bytes - 1};
bench_payload rows[] = {{7, -3, 0.25, 1, bench_string_new(text)}};
bench_storage_put_slice(s, (bench_payload_slice_view){rows, 1});
bench_drop_payload(&rows[0]);
```

The [projection control](../storage/develop.rs) explicitly selects
`expand_param!(Payload).variant(fun!(borrow))` and
`expand_param!(&[Payload]).reconstruct()`. Its caller passes
`(bench_storage_put_slice_p1_w2_rows){input, n}`. Those rows hold **borrowed**
label pointers. Keep that declaration when multiple rows share a label or
the constructor has work to do. The [shared-label check](../slice/shared.c)
only runs there. Never cast those rows to the direct type. The
[generation test](../../../prebindgen-c/src/record/tests.rs) rejects implicit
conversion of a slice, a missing opaque pointee and a selected constructor
without reconstruction. It checks the constructor call on the explicit path.
The same suite rejects packed, aligned and non-C layouts.

### What the direct call requires

* The [source](../storage/flat.rs) and generated mirror use a 40-byte
  stride and size, alignment 8, and offsets 0, 8, 16, 24 and 32 for
  `id`, `seq`, `value`, `flag` and `label` on x86_64-unknown-linux-gnu
  with default features. [Rust](direct-flat.rs) and [C](loans.c) assert these values and two-row size
  independently. Generated Rust also checks each field type, size and
  alignment and compares offsets, size and alignment with the carrier.
  Regenerate both sides together when changing targets, features or types.
* Supply a contiguous, aligned, initialized array in one live allocation,
  with total size at most `isize::MAX`. Use only 0 and 1 for the flag.
  These are caller obligations. Invalid Rust values can cause undefined
  behavior before a Rust check could run. A null data pointer is supported
  only at zero length. Keep the array and pointees stable, readable and
  unchanged throughout the call and disjoint from exclusive storage access.
* A null label denotes `None`. For `Some`, move a fresh `bench_string_new`
  result into exactly one field. That factory returns the original pointer
  from `Box::into_raw(Box::new(string))` in the same library. The nullable
  pointer represents `Option<Box<String>>` for this sized type. Keep its
  allocation and provenance intact. A C string, borrowed handle, duplicate
  owner or recreated pointer cannot substitute for it. Never call
  `bench_drop_label` on a label owned by a row. Drop each owning row once
  after the last loan. The generated drop clears its slot.
* The runner checks that the generated wrapper uses the view's pointer and
  length with `from_raw_parts` and calls the unchanged source. An untimed
  Rust index probe using the same slice declaration returns each original
  row address. The client checks both flag values, unchanged pointers and
  contents across three puts. It releases and overwrites the input before
  reading storage, clears a nonempty batch with `{NULL, 0}`, drops storage
  and checks the independent output in order. It drops each returned label
  and frees the output array separately.

## Measurements

**No slice put showed a repeatable slowdown against 0.5.1.** With 16
labelled rows the direct put was faster than projection in all 18 pairs,
by a paired median of 55.6%. Without labels it was faster in all 18 pairs
by a median of 57.8%, below the unusually large same-build threshold of
67.2%. The noise on this shared host limits sensitivity to small changes.

The [raw timings](results/samples.csv) cover 13 cases on one Intel Core
i7-7700K host. The [scheduler](../slice/compare.py) shuffles cases in each
of 18 rounds. Each round visits three binaries in one order and then
reverses it. All six orders occur three times. Each process runs 100 warmup
calls, doubles the loop until it lasts at least 9 ms and times twice that
many calls. The [driver](../storage/driver.c) includes C argument passing,
the call, source work, replacement and any output cleanup. Preparation and
final disposal stay outside the window. The [caller patch](driver.patch)
changes the input type, view and disposal. Every slice put runs the same
`payloads.to_vec()` and replaces the previous batch. Both empty cases
replace already empty storage. Separate correctness checks clear live rows.

The [summary](results/summary.json) retains quartiles, paired direction
counts and same-build noise for all three comparisons. Each round compares
the two-run mean wall ns per call for each binary. A repeatable difference
needs at least 16 of 18 paired changes in the same direction and an absolute
median change larger than p90 of 36 absolute same-binary percentage shifts.
The table shows median ns per call, then paired median change / p90 noise
in percent. An asterisk marks a repeatable change.

| Operation, rows | Label | 0.5.1 | Projection | Direct | vs 0.5.1 % / noise | vs projection % / noise |
|---|---|---:|---:|---:|---:|---:|
| control | — | 1.96 | 2.11 | 1.61 | -14.8 / 34.4 | -14.1 / 37.5 |
| put by take 1 | absent | 25.54 | 25.24 | 24.83 | -10.6 / 33.7 | -3.0 / 48.9 |
| put by take 1 | present | 76.81 | 77.51 | 78.42 | +4.2 / 67.1 | +4.0 / 39.4 |
| get 1 | absent | 9.29 | 14.39 | 15.44 | +52.3 / 49.9\* | +6.3 / 32.4 |
| get 1 | present | 43.25 | 65.25 | 65.37 | +45.3 / 42.8\* | +3.6 / 45.1 |
| put slice 0 | absent | 12.46 | 15.48 | 12.86 | +0.2 / 22.3 | -19.8 / 15.1\* |
| put slice 0 | present | 12.66 | 16.18 | 12.75 | +1.4 / 35.4 | -20.0 / 34.0 |
| put slice 16 | absent | 105.06 | 222.53 | 104.69 | -4.0 / 53.3 | -57.8 / 67.2 |
| put slice 16 | present | 1379.42 | 3332.26 | 1426.50 | +4.5 / 38.3 | -55.6 / 26.6\* |
| get vec 0 | absent | 5.39 | 4.44 | 4.58 | -14.2 / 40.4 | +2.1 / 52.3 |
| get vec 0 | present | 5.45 | 4.83 | 4.62 | -12.8 / 52.2 | +2.9 / 59.0 |
| get vec 16 | absent | 138.01 | 223.91 | 238.61 | +83.3 / 41.9\* | +6.2 / 40.4 |
| get vec 16 | present | 1340.68 | 1758.36 | 1720.61 | +32.2 / 79.9 | +6.1 / 53.9 |

### Allocation counts and other operations

The [separate counts](results/counts.csv) cover two processes per case and
build, each measuring 1,000 calls after warmup. The [glibc counter](../storage/counter.c)
counts requested bytes and includes the legacy C row array. Every pair
agreed, with balanced frees and zero reallocations.

| Put per call | 0.5.1 alloc / bytes | Develop projection | Direct |
|---|---:|---:|---:|
| Empty, either setting | 0 / 0 | 0 / 0 | 0 / 0 |
| 16 absent | 1 / 640 | 1 / 640 | 1 / 640 |
| 16 present | 33 / 1,232 | 65 / 1,824 | 33 / 1,232 |

All nonempty puts allocate a 640-byte vector. Each present label adds a
24-byte box and 13 bytes of text in storage. Reconstruction also creates
16 temporary boxes and text copies, adding 592 bytes. Its temporary rows
fit in the existing stack budget. The direct loan needs neither temporary
rows nor temporary labels.

No other operation showed a repeatable slowdown or changed its allocation
counts or bytes against the projection control. Compared with 0.5.1, the
two single gets and unlabelled 16-row vector get were still repeatably
slower in this run. Both modern builds spend one additional 24-byte allocation
on a labelled take or single get. They save the second 640-byte block on a
16-row vector get but allocate 16 extra 24-byte boxes when all labels are
present. That gives 49 allocations / 1,616 bytes versus 34 / 1,872 bytes
on 0.5.1. These take and getter differences are independent of the slice loan.

### Repeat on the same binaries

The first timing run overlapped the end of the C checks and Clippy. After
these finished, I [repeated](repeat.py) the full schedule on CPU 6 without
rebuilding. Both runs include all samples. The [repeat timings](repeat/results/samples.csv),
[counts](repeat/results/counts.csv) and [summary](repeat/results/summary.json)
are separate. The [build identities](repeat/results/provenance.json) and
allocation counts matched the first run byte for byte.

| Rows | Label | vs 0.5.1 % / noise | Agreeing pairs | vs projection % / noise | Agreeing pairs |
|---|---|---:|---:|---:|---:|
| 0 | absent | -3.0 / 49.9 | 12 | -16.8 / 46.6 | 16 |
| 0 | present | +6.7 / 44.1 | 11 | -19.7 / 31.9 | 18 |
| 16 | absent | +5.5 / 47.1 | 10 | -54.4 / 47.2\* | 18 |
| 16 | present | -3.2 / 43.1 | 10 | -61.3 / 44.3\* | 18 |

Both 16-row improvements over projection cleared the two checks in the
repeat. No put reached even 13 agreeing pairs against 0.5.1 in either run.
The repeat still had substantial host noise. These results meet the
specified slowdown and allocation checks on this host and leave small
latency differences unresolved. No other operation regressed repeatably
against projection. Against 0.5.1 the unlabelled single and 16-row vector
gets remained repeatably slower. The labelled single get rose 58.0%,
below its 61.0% noise threshold.

## Reproduce or audit

For [issue 1011](https://github.com/milyin/prebindgen/issues/1011), the
[fixture revision](https://github.com/milyin/prebindgen/commit/4e41318e42967a6b2bfc5715da35b05daf7b5fc2)
uses clean Git exports of [0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and [integrated develop](https://github.com/milyin/prebindgen/commit/a44c87f10568f731a7ca24f9f9676d8ef0788550).
Develop supplies both modern generators and runtimes. Only the fixture
changes. Both modern builds share the exported workspace, rebuilding the
benchmark crates and freezing each library, generated files and C programs
before the next step. As in the [original comparison](../storage/README.md),
the runner substitutes the storage source, declarations and include-only
library. The two unused helper entries in the disposable modern manifest
depend on an unrelated example type and are removed. Offline Cargo updates
four workspace dependency edges in the lock snapshot. The script checks
both resulting digests. Both generator and library use release opt-level 3.

Use x86-64 glibc Linux with cached Cargo dependencies for both lock snapshots,
Rust 1.93.0, GNU C, patch, Valgrind and Python 3. Run from the repository root
with a clean build environment and choose an available logical CPU.

```sh
set -eu
d=examples/bench-c-collections/direct
python3 -B "$d/repeat.py"  # audit both archived runs
out=$(mktemp -d)
CARGO_BUILD_JOBS=4 python3 -B "$d/measure.py" "$out" --cpu 6
python3 -B "$d/repeat.py" "$out"
cargo fmt --all -- --check
rustfmt --edition 2021 --check "$d/"*.rs
cargo test --offline -p prebindgen-c -p prebindgen-reprc -p perftest-c
cargo test --offline -p prebindgen-c naming::tests::naming_policy_headers_compile -- --ignored
cargo clippy --offline -p prebindgen-c --all-targets -- -D warnings
python3 examples/record-generated.py --check
for name in example-cbindgen perftest-c; do
    cc -std=c11 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-omit-frame-pointer \
        -I"examples/$name/generated" "examples/$name/c/smoke.c" -Ltarget/debug \
        -l"$(echo "$name" | tr - _)" -ldl -Wl,-rpath,"$PWD/target/debug" -o "$out/$name"
    "$out/$name"
done
```

The [runner](measure.py) checks all three drivers under Valgrind and with
ASan and UBSan on the C side. The two extra loan clients run separately
under both checks. No sanitizer or counter is linked into the timed drivers.
The [build identities](results/provenance.json) include the compiler versions,
fixture hashes, generated bindings and frozen artifact hashes. Paths in C
assertions can change binary hashes between builds.

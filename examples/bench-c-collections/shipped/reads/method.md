# Reproducing the owned-read comparison

A successful read gives the C caller a new owner. To measure that cost,
the [client](reads.c) keeps the ID sum and all result cleanup inside each
timed loop. Construction, input release, final ownership checks and
storage destruction stay outside. The only label inputs are null and
`"hello, payload"` (14 bytes). The [earlier driver](../driver.c) used
different IDs, 13-byte labels and conditional cleanup.

## Calls and controls

The [original single](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L274-L289)
seeds by take with ID 55 and sequence 5. On each success it adds 55
and drops the payload, even for null. The [migration](../../../../docs/migration-0.6.md#c--transfer-a-labelled-row-and-keep-independent-snapshots)
keeps the same lifetime. Each output slot is vacant before the call.

```c
// 0.5.1
payload_t p;
if (storage_get(s, &p)) {
    sum += p.id;
    payload_drop(&p);
}
```

```c
// develop
labelled_payload p;
if (labelled_storage_get(s, &p)) {
    sum += p.id;
    labelled_drop_payload(&p);
}
```

For the [original batch](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L332-L351),
seed by shared slice with ID and sequence 0 through 15. Release all
input owners before reading. Both seeds use value 3.5 and a true flag.
Each successful batch contributes 120. Traversal uses the actual legacy
output pointer and bound, which GCC reloads across payload drops.

```c
// 0.5.1
payload_t *rows = NULL;
uintptr_t len = 0;
if (storage_get_vec(s, &rows, &len)) {
    for (uintptr_t j = 0; j < len; ++j) {
        sum += rows[j].id;
        payload_drop(&rows[j]);
    }
    perftest_free(rows);
}
```

```c
// develop
labelled_batch batch;
if (labelled_storage_get_vec(s, &batch)) {
    labelled_payload_slice_view rows = labelled_batch_view(&batch);
    for (size_t j = 0; j < rows.len; ++j) sum += rows.data[j].id;
    labelled_drop_batch(&batch);
}
```

Keep the batch stationary and live while visiting the view. Its rows
and labels are loans. The single batch drop releases the entire result.

The `conditional_get` and `conditional_get_vec` controls keep the same
inputs and skip individual drops when the label pointer is null. The
modern batch already used one drop, so both modern batch cases run the
same linked function in separate launches. These controls describe the
earlier policy for this specific row type. They do not establish a
general rule for omitting destructors.

## Checks and builds

The [runner](compare_reads.py) reuses the [series runner](../slots/series.py)
and [shipped builder](../measure.py). Clean Git archives supply their own
manifests, flat source, generator and generated API. Default features and
locked dependencies follow the [shipped lock procedure](../README.md#build-and-verification).
Each build runs the same command with three jobs.

```sh
cargo build --release --locked -p perftest-c \
    --config profile.release.build-override.opt-level=3 \
    --message-format=json-render-diagnostics --offline
```

The runner checks both optimized profiles and compares each generated
header and Rust wrapper byte for byte with Git. It checks the modern
slice loan, single conversion, guarded vector and unique take registration.
It links each client to its own release and checks the loaded library
in every process. C flags are `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
with `-DLEGACY` only on A and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Source paths in assertions can change hashes across rebuilds.

The no-argument client checks absence before reading or releasing any
result, runs each loop on empty and seeded storage and validates two
singles and two batches after storage destruction. It checks distinct
blocks and label owners, order, all scalars, presence and length, releasing
one snapshot at a time before checking the next. The public string API
only exposes length. The C sanitizer build adds
`-fsanitize=address,undefined -fno-omit-frame-pointer`, enables leak
detection and halts on undefined behavior. Rust remains uninstrumented.
Valgrind separately checks the ordinary optimized clients with full
leak checking and all leak kinds treated as errors.

The `-DCOUNT` build alone links the [glibc counter](../../storage/counter.c).
It also checks C release counts, including zero on absence and 16 row drops
plus one block free per legacy primary batch. Each series uses two fresh
processes per side and case, each counting 1,000 calls after 100 warmups.
The unlabelled legacy batch checks interception of both 640-byte blocks.

## Timing and replay

Use x86-64 glibc Linux with both pins in Git, Python 3, Rust, GCC with
sanitizers, Valgrind, binutils and tar. Replay from the repository root
without rebuilding.

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/repeat.py"
python3 -B "$bench/reads/compare_reads.py"
```

For a fresh pair, omit `--offline` if needed. Choose a quiet allowed CPU
and check its sibling. Keep both series on the same core and builds.
The optional `--yield-host` defers new launches while a Java process,
a benchmark named `time` or a compiler or linker is active.

```sh
runner=examples/bench-c-collections/shipped/reads/compare_reads.py
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$runner" --build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=2
python3 -B "$runner" --measure "$out" --cpu "$cpu" --yield-host
python3 -B "$runner" --measure "$out" --cpu "$cpu" --yield-host
```

The [sampler](../../storage/run.py) shuffles eight cases each round
(seed 989), alternating ABBA and BAAB for 16 rounds per series.
A and B each run twice per round. After 100 warmups, each process
doubles the call count until at least 50 ms, then measures twice that
many calls for the nominal 100 ms sample. Every calibration and timed
sum is checked. The archive retains total wall and thread CPU nanoseconds,
calls and sums. Hashes are checked before and after each series.

For each round, divide the mean of B's two wall times per call by the
mean of A's two, subtract one and multiply by 100. Split these changes
by order and repeat the calculation for thread CPU. The
[shipped rule](../README.md#timing-protocol) requires at least 14 of
16 rounds agreeing with the median sign and an absolute median above
the inclusive p90 of the 32 within-build differences
(`100 × |second / first − 1|`). Require both series to clear the rule
in the same direction. This diagnostic gives no confidence bound.

## Linked instructions

The [archive](results/provenance.json) contains `objdump -d --no-show-raw-insn`
for the optimized timing loops and their library entry points. The client
uses GCC `noipa` and 64-byte alignment on the outer loop functions so they
remain identifiable and start at the same offset. There is one function
selection per timed interval. The shipped libraries retain their normal
link layout. Addresses are hexadecimal, with byte offsets modulo 64
in parentheses.

| Function | A | B |
|---|---:|---:|
| Single loop | 1780 (0) | 1780 (0) |
| Conditional single loop | 16c0 (0) | 16c0 (0) |
| Batch loop | 1f00 (0) | 1840 (0) |
| Conditional batch loop | 1e00 (0) | 1840 (0) |
| Single getter | 9350 (16) | 4dac0 (0) |
| Payload drop | 8ca0 (32) | 4d4c0 (0) |
| Batch getter | 96e0 (32) | 4df20 (32) |
| Batch view | — | 4d090 (16) |
| Array free or batch drop | 8fd0 (16) | 4d0a0 (32) |

- Both primary single loops call at `17c6`, test success at `17cc`, add
  the ID at `180b` and call the drop at `180e`. Only the controls test
  the label at `1717` and branch around the drop at `1722`. Inside the
  library, A tests the label immediately after loading it. B clears the
  five fields before testing the old label.
- On A, success at `1f6d` leads to a length check, an ID addition at
  `1f94`, a drop at `1f97` and a back edge at `1fa2` before the array
  free at `1fad`. The control checks the label at `1e8f`. Its two exit
  paths each free the block once.
- On B, the success test at `188c` guards the view at `1893`, the ID
  addition and 40-byte stride at `18b0` and `18b3`, and the one batch
  drop at `18c2`. The view returns the data pointer and length.

I also compiled the pinned original `perftest.c` with its own header and
[the earlier driver](../driver.c) with each header using GCC 15.2 and
`-std=gnu11 -O3 -fno-plt -c`. In `objdump -dr` the original
`bench_get` and `bench_get_vec` call the drop after each ID addition.
The earlier driver branches on the label in both singles and the
legacy batch. The controls preserve that choice while using the new
client's seeds, accumulator and loop structure. Code positions, branches,
conversions and cleanup all contribute to the comparison. These timings
cannot isolate the cost of the destructor or a generator change.

## Additional release checks

After both windows, use the same `out` from the build commands above.
These are correctness checks only. The original client's own timing
output does not enter the paired comparison.

```bash
set -eu
flags=(-std=gnu11 -O3 -fno-plt)
link=(-L. -lperftest_c '-Wl,-rpath,$ORIGIN')
(
    cd "$out/legacy"
    c=../callbacks/legacy/source/examples/perftest-c
    cc "${flags[@]}" "$c/c/perftest.c" -I"$c/include" "${link[@]}" -o original
    PERFTEST_N=1000 PERFTEST_VEC_N=16 ./original
)
(
    cd "$out/develop"
    src=../callbacks/develop/source
    c=$src/examples/perftest-c
    files=("$src"/target/release/build/perftest-c-*/out/labelled.h)
    gen=${files[0]%/*}
    for file in "$c"/generated/*; do cmp "$file" "$gen/${file##*/}"; done
    cc "${flags[@]}" -Wall -Wextra -Werror -DNDEBUG "$c/c/labelled_storage.c" \
        -I"$gen" "${link[@]}" -o shipped
    ./shipped
    cc "${flags[@]}" "$c/c/smoke.c" -I"$gen" "${link[@]}" -lm -o smoke
    ./smoke
    cd "$src"
    CARGO_BUILD_JOBS=3 cargo test --release --locked --offline --lib -p perftest-c \
        --config profile.release.build-override.opt-level=3
)
```

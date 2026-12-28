# Retained C callbacks that sum row IDs

A C subscriber may only need the row IDs, even when every row has text.
[The earlier comparison](../README.md#what-changed) also reads label
lengths and weights each row by position. This experiment measures the
[0.5.1 subscriber](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L54-L63)
separately. Switching from `storage_callback(s, handler)` to
`labelled_storage_callback(s, handler)` still adds 55. Switching from
`storage_callback_vec(s, handler)` to `labelled_storage_callback_vec(s, handler)`
still adds 120 for IDs 0 through 15, with either null or "hello, payload" labels.

## Results

**No repeatable slowdown. All four comparisons remain unresolved.**
Both launch orders favored develop by median in every case. Only the
batch with text cleared the [rule](#timing-protocol) in one series.
It was 8.26% faster in the first, with 15 of 16 rounds faster and 3.10%
same-build noise. The second showed a 7.78% gain with 13 of 16 faster
and 22.10% noise. Neither equality nor an improvement is established.

The unlabelled batch took 6.29% and 7.66% less time by paired median.
The [weighted batches](../timings.md) took 15.56–17.81% longer without
labels and about 20% less time with labels in the earlier shipped runs.
Those runs used a different client and revision. Keep both sets of results
separate. [Placement experiments](../offsets/README.md) show why neither
workload alone can identify a generator cause.

A (0.5.1) and B (develop) are median wall ns per dispatch across 32
launches each. The other numeric columns before the final count are
percentages. Change, quartiles, launch orders and thread CPU use paired
changes. Noise is same-build p90. Slower counts rounds where B took longer.

| Series | Call | Label | A ns | B ns | Change | Q1 to Q3 | ABBA | BAAB | CPU | Noise | Slower |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | Item | Null | 4.249 | 4.130 | -2.77 | -3.21 to -1.52 | -3.14 | -2.67 | -2.77 | 13.00 | 3/16 |
| 1 | Item | Text | 4.277 | 4.122 | -3.86 | -7.72 to -2.85 | -4.12 | -3.86 | -3.86 | 10.63 | 1/16 |
| 1 | Batch | Null | 7.600 | 6.992 | -6.29 | -10.04 to -5.06 | -5.41 | -7.47 | -6.29 | 22.02 | 3/16 |
| 1 | Batch | Text | 7.547 | 6.905 | -8.26 | -9.12 to -7.39 | -8.26 | -8.35 | -8.30 | 3.10 | 1/16 |
| 2 | Item | Null | 4.274 | 4.194 | -1.54 | -4.64 to -0.98 | -1.91 | -1.30 | -1.55 | 16.69 | 3/16 |
| 2 | Item | Text | 4.266 | 4.168 | -2.88 | -3.86 to +3.34 | -2.96 | -2.33 | -2.89 | 15.02 | 6/16 |
| 2 | Batch | Null | 7.612 | 6.995 | -7.66 | -9.78 to -6.16 | -7.25 | -7.96 | -7.65 | 21.03 | 3/16 |
| 2 | Batch | Text | 7.598 | 6.976 | -7.78 | -8.51 to -3.85 | -7.93 | -6.38 | -7.78 | 22.10 | 3/16 |

Both series ran on logical CPU 3 of an i7-7700K on 28 December 2026.
CPU 3 was fully busy in both. The p90 fraction of wall time off CPU was
at most 0.03% per case. Low off-CPU time does not exclude contention
on the sibling or frequency changes. The repeat noise above includes
all launches, without trimming.

| Raw wall and CPU | UTC | Sibling CPU 7 busy | One-minute load, start to end |
|---|---|---:|---:|
| [Series 1](results/series-1/samples.csv) | 12:02:28–12:03:37 | 3.05% | 1.72 to 1.68 |
| [Series 2](results/series-2/samples.csv) | 12:31:25–12:32:35 | 4.21% | 4.46 to 2.41 |

**Zero allocations, reallocations, requested bytes and frees** in all
dispatch cases on both builds. The [first](results/series-1/counts.csv)
and [second](results/series-2/counts.csv) series each ran two independent
count processes per case and build. Each counted 1,000 calls after 100
warmups and a separate positive probe that allocated and dropped a Rust
string. The timing binaries omit the [counter](../../storage/counter.c).

## What the caller does

The [client](ids.c) uses each library's own generated header. It seeds
one row by take or 16 rows by shared slice, releasing the original
batch rows and their labels before dispatch. It registers a handler
once with a pointer to a live 64-bit sum and a null drop function. The
single-threaded caller keeps that sum alive until it drops the handler.
Neither registration nor teardown is timed.

The item callback receives the context first on develop. The batch
callback also receives the pointer and length as a shared view.

```c
// 0.5.1
static void on_payload_vec(const payload_t *rows, uintptr_t n, void *ctx) {
    for (uintptr_t i = 0; i < n; ++i) *(uint64_t *)ctx += rows[i].id;
}

// develop
static void on_batch(void *ctx, labelled_payload_slice_view rows) {
    for (size_t i = 0; i < rows.len; ++i) *(uint64_t *)ctx += rows.data[i].id;
}
```

All row and label pointers are loans for that invocation. Never free
them or use them after returning. Separate audit handlers check length,
row order, every scalar, label presence and the 14-byte string length.
Each handler receives two calls on each of two successive stores. The
first store is destroyed before the next is created. The audit checks
one delivery after each dispatch and one context drop only when the
handler is released. The client checks the timed handlers’ totals outside the
clock after warmup, each calibration and the final loop.

Both C clients passed ASan and UBSan with leak detection against
uninstrumented Rust releases. Separate Valgrind runs reported zero errors.
A made 167 allocations and 167 frees (9,900 bytes) across the entire
check. B made 161 of each (9,756 bytes). The generated headers and Rust
wrappers matched both pins, including all six develop snapshots. All
25 develop `perftest-c` library tests passed in release mode.

## Linked instructions

The table gives linked addresses and offsets modulo 64 in bytes. See
`linked` for each build in [provenance](results/provenance.json).

| Symbol or instruction | A address | A offset | B address | B offset |
|---|---:|---:|---:|---:|
| C item | 0x1680 | 0 | 0x1670 | 48 |
| C batch | 0x1690 | 16 | 0x1680 | 0 |
| First add in the batch loop | 0x16b0 | 48 | 0x16a0 | 32 |
| Library item entry | 0x8fe0 | 32 | 0x4d860 | 32 |
| Library batch entry | 0x9140 | 0 | 0x4d990 | 16 |
| Rust item dispatch | 0xa2d0 | 16 | 0x63460 | 32 |
| Rust batch dispatch | 0xa870 | 48 | 0x63910 | 16 |

I compiled the original `perftest.c` with its header using
`cc -std=gnu11 -O3 -fno-plt -c`. Both linked C callbacks on A matched the
original object instructions byte for byte (11 and 48 bytes). On both
sides the item loads one ID and adds it to the context. The batch tests
length, computes the end pointer and loops over an add, a 40-byte
advance, a store, a compare and a branch. Argument registers differ.
There is no delivery counter, label test, length call or positional
multiply in these callbacks. I confirmed the latter two in both builds
of the [weighted client](../../storage/callbacks/dispatch.c) with
`objdump -dr`. The library entries also differ. A checks both pointers
before calling through the GOT. B saves additional registers and calls
through the GOT without those tests on the normal path.

I followed the normal calls using `readelf -rW`, `nm -SC` and
`objdump -dC`. The two Rust dispatch bodies matched byte for byte
across builds. The 79-byte item function walks 40-byte rows and calls
the handler for each. The 24-byte batch function passes the array and
length to the handler with an indirect jump.

### Check against the updated target

[The borrowed-write change](https://github.com/milyin/prebindgen/pull/1200)
landed between series. I kept B fixed and separately built the
[new target](https://github.com/milyin/prebindgen/tree/bde263d67858c791d69845c856d275720c21caf5)
with the same release settings. Its labelled header and wrapper matched
the snapshots. The same client passed all four smoke and count checks,
C ASan/UBSan and Valgrind (161 allocations and frees). The timed C
executable hash and both exported callback entry addresses matched B.
The Rust dispatch bodies still matched but moved to 0x60ef0 and 0x61490.
The timing results apply to the pinned builds only.

## Timing protocol

The [runner](compare_ids.py) uses the [shipped harness](../measure.py),
[series checks](../slots/series.py) and [storage sampler](../../storage/run.py).
Each series has 16 rounds. Cases are shuffled with seed 989 each series.
Even rounds starting at zero launch ABBA and odd rounds BAAB. Each
launch warms up 100 times, doubles calls until at least 50 ms, then
times twice that many calls. The target is nominally 100 ms. Wall and
thread CPU time cover the dispatch loop. The sum is reset before timing.

The [shipped rule](../README.md#timing-protocol) uses each round's
mean wall ns per call for each build. Change is 100 × (B / A − 1).
A series resolves a direction when at least 14 of 16 changes agree with
the median's sign and its magnitude exceeds the inclusive p90 of 32
same-build differences, 100 × |second / first − 1|. A repeatable loss
requires both quiet series to clear the rule in that direction. An
unresolved result leaves open a smaller change.

## Build and replay

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef).
B is [integrated develop](https://github.com/milyin/prebindgen/tree/9b9ef1b2681ec9aebc3374159a8f3d1971f325e8).
The [provenance](results/provenance.json) records the exact revisions,
commands, tool versions, profiles, SHA-256 hashes, memory checks, linked
instructions and host activity. The runner builds clean Git archives
with the shipped locks and default features. Both library and generator
use release opt-level 3 without debug assertions. C uses GCC 15.2 with
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror` and `-DLEGACY` only on A.
Both use the normal shared library link with `-L. -lperftest_c
-Wl,-rpath,$ORIGIN -ldl`. No placement flags or linker scripts are used.
Every launch checks the loaded library. Artifact hashes are checked
before and after each series. Embedded source paths can affect hashes.

Replay from the repository root with both pinned commits available.
The other commands replay the earlier weighted comparison and placement
controls independently.

```sh
bench=examples/bench-c-collections/shipped
python3 -B "$bench/ids/compare_ids.py"
python3 -B "$bench/repeat.py"
python3 -B "$bench/repeat_offsets.py"
```

For fresh results use x86-64 glibc Linux, Git, tar, Python 3, Rust and
Cargo 1.93.1, GCC with sanitizers, binutils and Valgrind. Omit
`--offline` to fetch missing locked crates. Each measurement appends
one complete series to the same build and replays the archive so far.
Choose an allowed core with a quiet sibling before both runs.

```sh
runner=examples/bench-c-collections/shipped/ids/compare_ids.py
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$runner" --build "$out" --offline
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$runner" --measure "$out" --cpu "$cpu"
python3 -B "$runner" --measure "$out" --cpu "$cpu"
for side in legacy develop; do
    objdump -d --disassemble=on_payload "$out/$side/time"
    objdump -d --disassemble=on_payload_vec "$out/$side/time"
done
```

To repeat the snapshot and test checks after building, use the same shell.

```sh
(
    set -eu
    cd "$out/callbacks/develop/source"
    generated=$(dirname "$(find target/release/build -path '*/perftest-c-*/out/labelled.h')")
    for file in examples/perftest-c/generated/*; do
        cmp "$file" "$generated/${file##*/}"
    done
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)
```

# C Calculator history snapshots

For [issue 1151](https://github.com/milyin/prebindgen/issues/1151), the
[C driver](history.c) reads the length and last recorded value, then releases
the snapshot. Each process starts with a new calculator and performs 0, 1, 2
or 16 additions of 1 before warmup. Setup and calculator destruction are
outside the measurement. Each ABI supplies an independent snapshot.

- [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
  returns a pointer and writes a length. The caller uses `example_free`.
- [PR 1144](https://github.com/milyin/prebindgen/tree/aba8af3a14b15991e7b6487bcc365c8c27aa8588)
  boxes a cloned vector. The caller obtains a view and drops the owner.
- [Rows](https://github.com/milyin/prebindgen/tree/75480014955c875746a9d03e400b31f9211fb15c)
  copy the calculator's slice directly into the final row block. The caller
  reads the result and uses the typed row freer, including for an empty result.
  See the [caller contract](../../../../docs/migration-0.6.md#c--validate-calculator-transfers-and-recover-from-errors).

## Allocations and requested bytes

Each count executable links the [glibc counter](../counter.c). Each of two
fresh processes per size and build checks 1,000 individual calls after 100
warmups. The rows binary runs in both pairs. Counts must agree on every call.
Bytes exclude allocator overhead.

| Values | 0.5.1 allocations | PR 1144 allocations | Rows allocations | 0.5.1 bytes | PR 1144 bytes | Rows bytes |
|---:|---:|---:|---:|---:|---:|---:|
| 0  | 0 | 1 | 0 | 0 | 24 | 0 |
| 1  | 2 | 2 | 1 | 16 | 32 | 8 |
| 2  | 2 | 2 | 1 | 32 | 40 | 16 |
| 16 | 2 | 2 | 1 | 256 | 152 | 128 |

All 32 count samples across the [0.5.1 pair](results/legacy/counts.csv) and
[PR 1144 pair](results/parent/counts.csv) had balanced frees and zero
reallocations. The empty result saves the parent's 24-byte box.
Populated results use one allocation of eight bytes per value.

## Release timings

**All eight comparisons cleared the repeatability threshold on this host.**
Median paired wall time fell by 34.9–40.9% versus 0.5.1 and 33.4–64.0%
versus PR 1144. No measured size showed a remaining loss. Thread CPU time
also fell in all rounds. Times below are median wall nanoseconds per call
on an Intel Core i7-7700K running x86-64 Linux, Rust 1.93.0 and GCC 15.2.
Each control has its own set of rows timings.

| Control | Values | Control ns | Rows ns | Change | Noise | Faster rounds |
|---|---:|---:|---:|---:|---:|---:|
| 0.5.1 | 0 | 8.636 | 5.149 | -38.606% | 15.121% | 16/16 |
| 0.5.1 | 1 | 22.465 | 14.347 | -37.605% | 13.993% | 16/16 |
| 0.5.1 | 2 | 22.151 | 14.362 | -34.904% | 18.918% | 16/16 |
| 0.5.1 | 16 | 24.640 | 14.680 | -40.907% | 9.779% | 16/16 |
| PR 1144 | 0 | 14.241 | 5.098 | -64.030% | 9.450% | 16/16 |
| PR 1144 | 1 | 21.459 | 13.552 | -37.196% | 7.918% | 16/16 |
| PR 1144 | 2 | 21.371 | 14.361 | -33.390% | 12.333% | 16/16 |
| PR 1144 | 16 | 22.667 | 14.446 | -35.950% | 9.621% | 16/16 |

The [storage sampler](../README.md#sampling-and-interpretation) runs each
control against the same rows executable separately. Each pair has 16 shuffled
rounds, alternating ABBA and BAAB with the control as A. Each slot is a fresh
process pinned to CPU 6. After 100 warmups it doubles the loop until at least
9 ms, then times twice that many calls once. No counter, sanitizer or Valgrind
runs inside the timing process. The CSV label field is always zero because
history has no labels.

Change is the median of the 16 within-round percentage changes between
two-run means. Noise is the inclusive 90th percentile of the absolute
second-versus-first percentage differences for the same binary pooled over
both builds. A repeatable difference must exceed noise in magnitude with at
least 14 rounds agreeing on direction. These end-to-end costs include caller
checks and cleanup. They do not isolate the generator or predict other hosts.

Raw wall and thread CPU times, call counts and checksums are in the
[0.5.1 samples](results/legacy/samples.csv) and [PR 1144 samples](results/parent/samples.csv).
The [0.5.1 summary](results/legacy/summary.json) and
[PR 1144 summary](results/parent/summary.json) include inclusive quartiles.

## Reproduce

Use x86-64 glibc Linux with Git history for all three revisions, tar, Python
3.9+, GCC, Valgrind and Rust. See [provenance](results/provenance.json) for
the exact toolchains, profiles, commits, CPU and hashes. Run from the
repository root. To audit the committed results without rebuilding, run

```sh
python3 -B examples/bench-c-collections/storage/history/compare.py
```

For a new measurement, use an allowed logical CPU and an empty output
directory. If needed, populate Cargo's cache first with the two existing lock
snapshots. The rows build uses the same dependencies as its parent with
one additional edge to a workspace crate.

```sh
export RUSTUP_TOOLCHAIN=1.93.0
storage=examples/bench-c-collections/storage
cache=$(mktemp -d)
for revision in 5e149f869710dfb71162c5af854c20e3ccb44cef aba8af3a14b15991e7b6487bcc365c8c27aa8588
do
    mkdir "$cache/$revision"
    git archive "$revision" | tar -xC "$cache/$revision"
    case "$revision" in
        5e14*) lock="$storage/legacy.lock.snapshot" ;;
        *) lock=examples/bench-jni-storage/B.lock.snapshot ;;
    esac
    cp "$lock" "$cache/$revision/Cargo.lock"
    (cd "$cache/$revision" && cargo fetch --locked)
done
out=$(mktemp -d)
python3 -B "$storage/history/compare.py" "$out" --cpu 6
```

The runner builds clean archives with `cargo build --offline --locked --release
-p example-cbindgen`. Both generated files must match Git for each build.
It compiles C11 with `-O2 -Wall -Wextra -Werror`, checks library identity
with `dladdr`, runs untimed Valgrind checks and verifies artifact hashes.
The replay checks fixture hashes, revisions, release profiles, complete
grids, order, checksums, exact counts and both summaries.

# C shared slice reconstruction

[Issue 999](https://github.com/milyin/prebindgen/issues/999) compares the generated
C boundary with a shared slice of 40-byte payloads. The same Rust storage function
replaces its contents with `payloads.to_vec()` in every build.

**The candidate removes a 640-byte allocation per 16-row call. Latency
parity remains open.** Develop reproduced the regression against 0.5.1
at +302.0% without labels and +120.9% with labels. The candidate still
took 271.7% and 115.5% longer respectively. Against develop the paired
medians improved 6.2% and 3.3%, both within same-build noise. Empty puts
still cost about 3 ns more than 0.5.1 even without row or label work.

Median wall ns per call, followed by paired median change and same-build
p90 noise in percent. Asterisks mark changes meeting both repeatability
criteria. The full quartiles and agreement counts are in the summary.

| Operation and rows | Label | 0.5.1 | Develop | Candidate | vs 0.5.1 % / noise | vs develop % / noise |
|---|---|---:|---:|---:|---:|---:|
| control | — | 1.96 | 1.97 | 1.97 | +0.3 / 3.1 | -0.6 / 9.2 |
| storage_put_by_take 1 | absent | 22.73 | 20.73 | 20.41 | -10.0 / 8.6\* | -1.4 / 4.4 |
| storage_put_by_take 1 | present | 54.04 | 56.55 | 56.11 | +3.3 / 6.6 | -0.7 / 3.4 |
| storage_get 1 | absent | 10.79 | 12.77 | 12.58 | +25.0 / 17.9\* | -1.7 / 4.0 |
| storage_get 1 | present | 30.46 | 45.10 | 45.04 | +50.6 / 5.9\* | +0.1 / 4.0 |
| storage_put_slice 0 | absent | 9.20 | 12.69 | 12.11 | +33.6 / 6.8\* | -3.9 / 7.9 |
| storage_put_slice 0 | present | 9.14 | 12.66 | 12.08 | +33.1 / 6.8\* | -3.7 / 7.2 |
| storage_put_slice 16 | absent | 46.61 | 175.91 | 174.14 | +271.7 / 10.9\* | -6.2 / 15.8 |
| storage_put_slice 16 | present | 472.59 | 1048.57 | 1014.36 | +115.5 / 4.6\* | -3.3 / 4.1 |
| storage_get_vec 0 | absent | 4.17 | 5.40 | 5.67 | +35.3 / 3.4\* | +5.0 / 4.3\* |
| storage_get_vec 0 | present | 4.16 | 5.41 | 5.66 | +35.7 / 3.4\* | +4.9 / 4.4\* |
| storage_get_vec 16 | absent | 78.75 | 179.17 | 176.69 | +144.4 / 20.5\* | -0.6 / 24.3 |
| storage_get_vec 16 | present | 529.82 | 870.47 | 847.13 | +59.0 / 5.6\* | -2.2 / 5.6 |

The only repeatable slowdowns against develop were the identical empty
vector-get workloads, around 0.26 ns. [An isolated repeat](results/empty/summary.json)
on the same binaries (16 ABBA/BAAB rounds, 36 ms target) measured +5.06%
versus 3.65% noise and +4.36% versus 5.68% noise. Both had 16 positive
pairs. [Timings](results/empty/samples.csv) and [counts](results/empty/counts.csv)
are separate from the primary run. The two C timing executables have the
same hash. Only the put wrapper differs in the generated Rust. Disassembly
shows the same empty getter operations at different addresses, including
the exported function at 0x14a10 and 0x13490 respectively. Binary placement
is a possible factor. The cause remains open. All other operations have
unchanged allocation counts and bytes against develop.

## Where the allocations go

| Per call | 0.5.1 | Develop | Candidate |
|---|---:|---:|---:|
| Empty, either label setting | 0 / 0 B | 0 / 0 B | 0 / 0 B |
| 16 absent | 1 / 640 B | 2 / 1,280 B | 1 / 640 B |
| 16 present | 33 / 1,232 B | 66 / 2,464 B | 65 / 1,824 B |

* Required storage allocates 16 × 40 bytes. Each present label adds a 24-byte
  box and 13 string bytes. The source drops its old batch on replacement.
  A zero-length put still calls the source and clears prior contents. In the
  timing loop it replaces an already empty batch. Both empty cases are identical.
* The [legacy declaration](../storage/legacy.rs) opts into a direct shared
  `repr(C)` slice with trusted fields. This is the matched loan control. The
  [current declaration](../storage/develop.rs) requests reconstruction from
  projected fields. The wrapper must read each field, decode the byte flag,
  interpret optional pointers and invoke [borrow](../storage/develop-flat.rs).
  Develop allocates another 640 bytes for those rows and then drops them.
* Explicit conversion now has 1 KiB of stack space per slice temporary.
  Sixteen rows fit, saving that allocation and free. Longer inputs use
  vector capacity. The budget adds up across simultaneous temporaries.
  [The numeric control](../../perftest-c/src/conversion_allocations.rs)
  compares direct and explicitly reconstructed i64 inputs over 1,000 calls
  per length. Direct loans preserve addresses without allocation. Explicit
  nonempty copies have separate addresses, allocate nothing through 128 rows
  and allocate once for 129 and 65,536 rows, with no reallocations.
* The constructor still clones each borrowed label and boxes it. The temporary
  owns those values until the call returns. These 32 allocations / 592 bytes
  remain in addition to the required storage clone. Changing an arbitrary
  constructor or moving its inputs would violate the declaration.

A direct loan here needs a [verified C mirror](https://github.com/milyin/prebindgen/issues/937)
of the actual source record, with target and feature specific size, alignment,
stride, offsets, valid bool values, and a representation and lifetime contract
for [optional boxed strings](https://github.com/milyin/prebindgen/issues/926).
Nonnull handles would have to meet the source's allocation, validity and aliasing
requirements throughout the loan. The current projection accepts borrowed
label pointers and converts bytes to bool. Matching sizes or offsets alone
cannot establish that contract or authorize bypassing a selected constructor.
The candidate neither casts foreign rows nor changes the caller's ownership.

## Evidence

[Raw samples](results/samples.csv), [counts](results/counts.csv),
[paired statistics](results/summary.json) and [build identities](results/provenance.json)
cover the 13 cases on one host. The [pinned fixture](https://github.com/milyin/prebindgen/tree/14b36e1a64817d9a3dafce822702fd33197c2fd4/examples/bench-c-collections/storage)
supplies all Rust source operations, C calls, warmups, checks, allocation
interception and summary arithmetic. The initial two-build runs supply frozen
artifacts only. The reported measurement reuses one legacy build throughout.
For each shuffled case in 18 rounds, run each of the three binaries once,
then reverse the order. Cycle through all six permutations three times.
The [script](compare.py) retains all 1,404 timings and 78 separate counts.
Each pair uses the fixture's within-round percentage change between two-run
means. The summary gives inclusive quartiles, a direction count and a noise
threshold (p90 of 36 absolute same-binary percentage shifts). A repeatable
change exceeds that threshold in magnitude and agrees in at least 16 rounds.

Timing includes C caller work, conversion, source work, replacement and
required output disposal. Setup and final teardown are untimed. The driver
checks every field, count, order, repeated borrowing, clear after nonempty
input and storage contents after releasing the input labels. Valgrind checks
each timing executable separately. Timing differences between label settings
include destruction and storage cloning. They cannot isolate the time inside
one allocator call or constructor.

[An additional untimed check](shared.c) lends one shared label to multiple
rows with null labels interspersed, repeats each call three times and
releases the handle exactly once before reading storage. Valgrind reported
zero errors and zero outstanding blocks on both projected builds for 24,
25 and 26 rows. The total fell from 768 allocations / 37,704 bytes to
765 / 34,824 bytes. The 2,880 bytes saved equal three 24-row buffers.
The aligned region can be smaller than 1 KiB. On this toolchain, 25 of
these 40-byte rows already take the vector path.

## Reproduce

From the repository root on x86-64 glibc Linux with the tools and cached
dependencies in the provenance file, use an available CPU (6 here).
The pinned fixture predates the renamed example helper dependency. That
helper requires CanonMillis, absent from the benchmark flat source. The
temporary Cargo wrapper removes the two unused helper dependency entries
from the exported perftest-c manifest only. Offline Cargo then adds two
workspace edges to the exported lock (covertest-kotlin to covertest-helpers,
prebindgen-jni to tempfile). The digest checks the entire adjusted lock.
Package versions, generator, runtime, measured source, pinned worktree and
legacy build are unchanged by this preparation.

```sh
set -eu
out=$(mktemp -d)
git worktree add --detach "$out/pinned" 14b36e1a64817d9a3dafce822702fd33197c2fd4
export PYTHONPATH="$out/pinned/examples/bench-c-collections/storage"
slice=examples/bench-c-collections/slice
# Audit the committed results without building
python3 -B "$slice/compare.py" "$slice/results"

mkdir "$out/shim"
cat > "$out/shim/cargo" <<'SH'
#!/bin/sh
set -eu
if [ "$1" = build ] && [ -d prebindgen-declarations ]; then
    sed -i '/^cov_helpers = /d' examples/perftest-c/Cargo.toml
    "$REAL_CARGO" tree --offline -p perftest-c >/dev/null
    echo '2abec44b72c65ec3d9b31a1c4982deca231ba943f6a4788952f09d90ede1f518  Cargo.lock' | sha256sum -c - >&2
fi
exec "$REAL_CARGO" "$@"
SH
chmod +x "$out/shim/cargo"
(
    export REAL_CARGO="$(command -v cargo)" CARGO_BUILD_JOBS=5
    export PATH="$out/shim:$PATH"
    python3 -B "$PYTHONPATH/run.py" "$out/base" --offline --cpu 6 \
        --develop af5fbe3ef23b89b59de469b3a6410d29d51dcdd1
    python3 -B "$PYTHONPATH/run.py" "$out/candidate" --offline --cpu 6 \
        --develop d44ce9afb4f22ee9de496c041d8acca33c1e2cad
)
python3 -B "$slice/compare.py" "$out/results" "$out/base" "$out/candidate"
python3 -B "$slice/compare.py" "$out/results"
for d in "$out/base/develop" "$out/candidate/develop"; do
    cc -std=c11 -O3 -Wall -Wextra -Werror -I"$d" "$slice/shared.c" \
        -L"$d" -lperftest_c -Wl,-rpath,'$ORIGIN' -o "$d/shared"
    valgrind --leak-check=full --error-exitcode=9 "$d/shared"
done
# Isolated repeat with the same two projected builds
(
    cd "$out"
    mkdir repeat
    ln -s "$out/base/develop" repeat/develop
    ln -s "$out/candidate/develop" repeat/candidate
    taskset -c 6 python3 -B - <<'REPEAT'
from pathlib import Path
import run
run.SIDES = ("develop", "candidate")
run.CASES = [(4, 0, 0), (4, 0, 1)]
out = Path("repeat").resolve()
run.summarize(out, *run.measure(out, 16, 36))
REPEAT
    diff -u base/develop/bindings.rs candidate/develop/bindings.rs || test "$?" = 1
    for d in base candidate; do
        objdump -dC --no-show-raw-insn "$d/develop/libperftest_c.so" > "$d.asm"
    done
)
git worktree remove "$out/pinned"
```

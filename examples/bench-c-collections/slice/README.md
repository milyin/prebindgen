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
the exported function at 0x14a10 and 0x13490 respectively.
The [placement control](#empty-getter-placement-control) below isolates
the effect of moving the native getter. All other operations have
unchanged allocation counts and bytes against develop.

## Empty getter placement control

**The slowdown followed the address of the native Rust getter.** Both
revisions slowed down when `perftest_flat::storage_get_vec` moved to its
candidate offset. Matching locations removed the repeatable difference
between revisions. The original measurements above stand for those
particular binaries. These results explain the empty read on this host
and leave the slice-put latency and labelled allocation gaps open.

In response to [review](https://github.com/milyin/prebindgen/pull/1010#issuecomment-7870118931),
I used the two frozen libraries above and relinked disposable copies of both
release exports. The [diagnostic](placement.py) sets three function offsets
relative to the library base. The first letter selects the exported C wrapper
and its panic boundary together. The second selects the native Rust getter.
For example, AB holds the wrapper and boundary at develop offsets and puts
only the native getter at the candidate offset.

| Location | Wrapper | Boundary | Native getter |
|---|---:|---:|---:|
| A (archived develop) | 0x14a10 | 0x13290 | 0x15070 |
| B (archived candidate) | 0x13490 | 0x13a90 | 0x14f20 |

The table shows paired median change in percent for the two identical
empty cases (label flag 0 / 1). Asterisks mark changes that cleared the
noise and direction checks. The [full results](results/placement/summary.csv)
include ns per call, paired quartiles, p90 noise and agreement for every
comparison, including the reciprocal control moving only the wrapper and
boundary.

| Before → after | Flag 0 | Flag 1 |
|---|---:|---:|
| Original develop → original candidate | +5.265\* | +4.067\* |
| Develop AA → candidate BB | +3.821 | +4.350\* |
| Develop BB → candidate AA | −4.963\* | −3.673 |
| Develop AA → candidate AA | +0.120 | −0.015 |
| Develop AB → candidate AB | +0.346 | +0.402 |
| Develop BA → candidate BA | +0.189 | −0.241 |
| Develop BB → candidate BB | −0.665 | +0.552 |
| Develop AA → develop AB | +4.288\* | +3.825\* |
| Develop BA → develop BB | +4.614\* | +4.163\* |
| Candidate AA → candidate AB | +4.231\* | +4.407\* |
| Candidate BA → candidate BB | +4.317 | +4.003 |

Moving only the native getter from A to B cost 3.825–4.614% across eight
comparisons. All had at least 18 slower pairs out of 20 and six exceeded
their same-build noise threshold. Moving only the wrapper and boundary
changed medians by at most 0.56% in magnitude, all within noise. Swapping
the complete placements reversed the direction. At each matched placement
the difference between revisions was below 0.7% in magnitude, within noise
and without a consistent direction.

The [hashes](results/placement/hashes.json) show identical wrapper,
boundary and remaining `.text` bytes within each native-only pair. The
linker holds the start of the remaining `.text` at 0x15100. The script
checks the requested addresses and compares the 44-byte native functions
across the eight relinks, excluding the four-byte displacement of the
nonempty path's relative call. Both C executables (time and count) are
unchanged across all ten builds. The test isolates placement sensitivity
without identifying a specific processor mechanism. It introduces no
alignment requirement in the generator or production build.

All ten binaries passed the fixture's content, ownership and Valgrind
checks. The [40 allocation samples](results/placement/counts.csv) were
all zero. For the [800 timings](results/placement/samples.csv), each of
20 rounds runs all ten builds in forward and reverse order for each flag
on CPU 6 with a 36 ms target. The order rotates once per round and is
reshuffled after ten rounds. Each comparison uses the original fixture's
paired means and requires at least 18 agreeing rounds and a change larger
than p90 of the 40 same-build shifts.

### Fresh fixture repeat

I repeated the diagnostic from a new checkout of the pinned fixture after
[review](https://github.com/milyin/prebindgen/pull/1010#issuecomment-7870293490).
Both C executable hashes changed from the archive and matched across all ten
builds in the repeat. The original offsets also changed. The eight controlled
relinks still hit the same requested locations.

| Original in repeat | Wrapper | Boundary | Native getter |
|---|---:|---:|---:|
| Develop | 0x14a30 | 0x132b0 | 0x15090 |
| Candidate | 0x134c0 | 0x13ac0 | 0x14f50 |

The [run provenance](results/placement-repeat/provenance.json) separates
observed locations from requested layouts. The [hashes](results/placement-repeat/hashes.json),
[timings](results/placement-repeat/samples.csv), [counts](results/placement-repeat/counts.csv)
and [paired comparisons](results/placement-repeat/summary.csv) can be audited
independently of the original run.

With the fresh original layouts the candidate was **4.342% and 4.509%
faster** on empty reads, reversing the archived difference. Moving only
the native getter from A to B still slowed reads by 4.198–4.788%. Three
of the eight comparisons cleared both repeatability checks. At matched
layouts all eight differences stayed within noise (at most 0.792% in
magnitude). This repeat tests placement sensitivity on the same host.
It does not establish a general speedup or slice-put parity.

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
The placement test uses GNU nm, objdump and objcopy (binutils 2.38)
and Rust 1.93.0's default linker. Use a clean build environment with
no compiler, linker or dynamic loader overrides.

The pinned runner passes absolute C source paths to the compiler. Assertions
can embed those paths in both callers, so a new fixture directory can change
their hashes. The placement test verifies each frozen build against its own
runner provenance and requires identical `time` and `count` binaries across
all ten builds in that run. Revisions and generated bindings must still
match the archive.

Keep the new `placement/provenance.json` with the hashes and CSVs for the
standalone audit. It records both runner inputs and the observed offsets
(wrapper, boundary, native getter) for each build. The two original libraries
may move. The eight relinks must hit the separately recorded targets for
AA, AB, BA and BB in the table above. The archived placement audit uses
the [original comparison provenance](results/provenance.json).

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
python3 -B "$slice/placement.py" "$slice/results/placement"
python3 -B "$slice/placement.py" "$slice/results/placement-repeat"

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
# Run after the other builds and measurements have finished
python3 -B "$slice/placement.py" "$out/placement" "$out/base" "$out/candidate"
python3 -B "$slice/placement.py" "$out/placement"
git worktree remove "$out/pinned"
```

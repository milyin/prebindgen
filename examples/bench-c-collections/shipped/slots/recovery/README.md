# Recovering borrowed C writes

C callers can keep a row and store an independent copy. In the first
quiet series, changing from `storage_put_by_read(s, &p)` in 0.5.1 to
`labelled_storage_put_by_read(s, &p)` on develop increased the median
without a label from 10.74 to 14.30 ns. Cloning directly into the
replacement vector brought it down to 11.20 ns with the same API.
The updating call went from 13.73 to 12.10 ns.

**Partial recovery.** Both null-label writes improved against develop
in both quiet series. The shared write still lost all 32 rounds to
0.5.1, clearing noise twice. It is the only repeatable candidate loss
against either reference. The update was faster than 0.5.1 in 30/32
rounds but missed the noise threshold twice.

| Call | Label | Develop vs 0.5.1 | Candidate vs develop | Candidate vs 0.5.1 |
|---|---|---:|---:|---:|
| Shared | null | +33.26% / +33.76% | −21.32% / −22.33% | +5.22% / +3.94% |
| Shared | text | +6.06% / +5.62% | −4.60% / −4.33% | +0.40% / +0.99% |
| Update | null | +9.20% / +10.17% | −12.26% / −12.61% | −3.82% / −3.93% |
| Update | text | +3.45% / +3.00% | −2.83% / −3.18% | +0.60% / −0.45% |

**Text writes remain unresolved.** The original shared text loss was
visible again but only cleared the rule once on this rebuild. Both text
medians improved against develop. Neither change cleared noise twice.
This leaves parity with 0.5.1 open.

**Getter controls.** Live text replacement was 5.07% and 4.96% slower
than develop in 29/32 rounds, clearing noise only in series 2. Against
0.5.1 the changes were +1.45% and +0.91%. The null live and vacant
getters were 8–12% slower than 0.5.1 with high repeat noise. No getter
difference resolved across the two series. Both Rust getter bodies
have matching disassembly after removing instruction addresses,
RIP-relative displacements and absolute targets. Live moved from 63930
to 614b0 and vacant from 63a60 to 615e0. Placement could matter here.
The measurements do not identify a cause for these shifts or for the
remaining shared-write gap.

## Host activity and selection

The [full tables](tables.md) retain all three windows on the same
Intel Core i7-7700K. Only series **2 and 3** decide the comparison.
A build started during series 1 at about 11:26:03 UTC, occupying the
sibling CPU and inflating noise. That entire series was set aside
during collection, before either repeat. No individual rounds were
trimmed. [Host samples](results/host.csv) record cumulative CPU ticks,
load averages and counts of Java and build processes about every two
seconds on CPU 0. The sibling is CPU 7 on the same physical core as CPU 3.
No sampled Java, Cargo, rustc, cc1 or ld processes appeared during the
two quiet windows. Short interference can escape this sampling.

| Series | 28 Dec 2026 UTC | CPU 3 busy | CPU 7 busy | Use |
|---|---|---:|---:|---|
| 1 | 11:24:32–11:28:16 | 100% | 60.80% | Contended, excluded |
| 2 | 11:33:05–11:36:55 | 100% | 5.81% | First quiet series |
| 3 | 11:37:27–11:41:15 | 100% | 2.39% | Second quiet series |

## What changed in the linked code

The [one-line change](https://github.com/milyin/prebindgen/commit/32f968b004caccd28e6f88721f99b8f3b7d089c2)
constructs the new one-element vector from `payload.clone()`. Assignment
still drops the entire previous vector. The update still calls the shared
writer before incrementing the caller. The generated C wrappers, panic
boundary, Rust loans, ABI and take implementation are unchanged.

These are hexadecimal addresses in the normal release libraries. The
first pair in each column is the C entry point and the second is the Rust
writer. The table gives shared then updating writes.

| Build | C shared / update | Rust shared / update | Rust take |
|---|---|---|---|
| 0.5.1 | 9900 / 9a50 | a580 / aab0 | a750 |
| develop | 4e220 / 4e350 | 63710 / 63b50 | 637f0 |
| candidate | 4e220 / 4e350 | 611a0 / 616d0 | 61370 |

In both modern links the successful C path saves three registers, reserves
48 bytes, calls the Rust writer through the GOT and restores the frame.
The old wrapper tests two pointers and saves one register. Both modern
entries stay at the same offsets, as do the live and vacant C getters
(4dcc0 and 4ddf0). Rust callees move.

* On develop the writers store all five fields at stack offsets 0x10,
  0x18, 0x20, 0x28 and 0x30. Calls at 637aa and 63bef use slot d8530.
  Its relative relocation resolves to take at 637f0.
* In the candidate the shared writer allocates the 40-byte block first.
  At 6124d–6125b it writes fields into that block. It then drops the old
  rows and buffer. The 15-byte update routine calls shared through d8278
  and increments the field at offset 8 once. Neither writer calls take.
  The change also alters allocation order when a label is present.
  These timings cannot price an individual call instruction or exclude
  effects from placement of the Rust bodies.

## Boundary control

[boundary.sh](boundary.sh) temporarily adds two C ABI forwarders to each
disposable modern source tree and saves separate diagnostic libraries.
Each forwarder calls the same Rust writer as its generated counterpart.
The generated entry retains the full panic boundary. The forwarder takes
references and omits that machinery, so it is only for valid inputs.
Both use the same caller and identical clone, replace, drop and sequence
work. The [probe](boundary.py) measures these entries within each library
in 16 alternating ABBA and BAAB rounds at 18 ms, with a separate process
for every launch. See [512 launches](results/boundary.csv) and [hashes](results/boundary.json).

In both diagnostic links `direct_read` and `direct_update` start at 1e200
and 1e210. Each saves one register and calls through precisely the same
GOT slot as the corresponding generated entry (4e240 and 4e370).
Slots d8278 and d8e00 resolve to 63730 and 63b70 on develop, 611c0 and
616f0 on the candidate. Adding the exports moved these bodies by 32 bytes
relative to their normal links.

| Call | Label | Develop generated / direct ns | Candidate generated / direct ns | Direct vs generated % on develop / candidate |
|---|---|---:|---:|---:|
| Shared | null | 13.38 / 13.02 | 11.07 / 10.66 | −2.24 / −3.30 |
| Shared | text | 30.96 / 30.62 | 30.05 / 29.80 | −1.22 / −0.60 |
| Update | null | 13.53 / 13.11 | 11.43 / 11.17 | −3.22 / −2.02 |
| Update | text | 31.51 / 30.75 | 30.40 / 29.91 | −3.06 / −1.07 |

No direct vs generated difference cleared same-build noise. The large
null-label reductions are visible even through the direct entries.
This points to the common Rust work. Entry points have different placement
and the probe always runs develop before candidate within a case. Use the
balanced normal links for release conclusions.

## Ownership and counts

The [new client test](../../../../perftest-c/src/labelled/owned.rs)
starts with three stored rows. The shared write frees four blocks
and clones the caller's box and bytes. Appending `!` to the input
leaves the stored `abc` intact. The next update stores `abc!` with
sequence 73 and advances the caller to 74 without replacing its label.
Dropping the caller leaves the stored copy readable.

The optimized slot clients checked absence, live replacement, vacant
initialization, readback and separate owner lifetimes. The counting client
also verifies individual frees. Each of the three sanitizer runs used C
ASan and UBSan with leak detection against an uninstrumented Rust release
library. Each separate Valgrind run had 1,269 allocations, 1,269 frees,
36,868 bytes and zero errors. Both modern clients also passed the
standalone `-O3 -DNDEBUG` storage test with empty, null and nonempty text.

All 144 count rows agreed across three builds and three windows,
two count processes per case and build in each. Each null write
allocated and freed one block of 40 bytes. Each text write allocated
and freed three blocks totalling 78 bytes. Both getters used zero
blocks without text and two totalling 38 bytes with text. There were
no reallocations. Counts are per call over 1,000 calls after 100 warmups.

## Kotlin controls

Both releases passed the full storage smoke test and the write caller
under `-Xcheck:jni`. The smoke test deliberately throws inside callbacks
to verify recovery. It reported PASS on both builds with no checked JNI
warnings. All 26 generated Kotlin and Rust files matched on each side.

[check.sh](check.sh) takes the read and take loops from
[Controls.kt](../../../../bench-jni-storage/take/Controls.kt), leaving out
the unrelated scalar calls. Both sides load the same jar. [jni.py](jni.py)
uses the [JNI schedule and flags](../../../../bench-jni-storage/measure.py)
on CPU 3, with library A from develop and B from the candidate. Timing
used unchecked JNI, G1, 256 MiB fixed heap, two active processors and
`-Xbatch`. Each of 128 fresh JVMs ran ten warmup passes then nine batches
of 16,000 calls per case. Readback follows each batch outside the timer.

Only the null borrow cleared the [JNI rule](../../../../bench-jni-storage/summarize.py)
twice. The intervals are ranks 4 and 13 of 16 round log changes converted
to percentages. The direction must also hold in both orders. Repeat
columns show median and maximum absolute repeat variation in percent.
See [raw batches](results/jni.csv) and [input hashes](results/jni.sha256).

| Call | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat | B repeat | Direction |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| take-null | 1 | 27.47 | 27.51 | +0.68 [-0.53, +1.97] | +0.19 | +0.63 | 2.28 (6.89) | 2.93 (6.49) | ? |
| read-null | 1 | 30.67 | 27.11 | -12.39 [-13.64, -8.52] | -11.31 | -12.16 | 4.07 (6.76) | 1.82 (9.34) | gain |
| take-text | 1 | 157.55 | 156.66 | -2.93 [-4.89, +0.87] | -0.38 | -1.61 | 2.12 (8.01) | 0.79 (3.94) | ? |
| read-text | 1 | 176.97 | 177.75 | +0.44 [-0.06, +1.07] | +0.74 | +0.33 | 0.59 (10.89) | 0.67 (2.18) | ? |
| take-null | 2 | 27.45 | 27.44 | -0.41 [-1.10, +1.32] | -0.81 | +0.36 | 0.83 (5.19) | 1.98 (6.28) | ? |
| read-null | 2 | 30.48 | 27.18 | -11.07 [-12.05, -10.36] | -12.32 | -10.49 | 2.58 (6.65) | 1.72 (12.56) | gain |
| take-text | 2 | 158.06 | 156.44 | -1.83 [-3.03, +0.31] | -0.53 | -3.41 | 2.16 (8.40) | 0.64 (7.07) | ? |
| read-text | 2 | 177.26 | 178.10 | +0.54 [-0.00, +1.68] | +0.41 | +0.89 | 0.50 (3.50) | 1.05 (3.64) | ? |

## Method

The [original caller](../slots.c) and [timing rule](../README.md#timing-protocol)
apply. [recover.py](recover.py) uses the shipped builder and executables.
The [raw results](results) record one schedule for all three comparisons.
Each series shuffles the eight cases with seed 989 in each of 16 rounds.
Launches alternate legacy, develop, candidate, candidate, develop, legacy
and the inverse starting with candidate. Restricting to any pair gives
eight ABBA and eight BAAB rounds. The three comparisons share observations,
so they are correlated. No samples are removed. A fresh process warms up,
calibrates to at least 50 ms then doubles the batch for the nominal 100 ms
window. Count processes run separately.

In the [tables](tables.md), A is the reference after “vs” and B the build
before it. Positive means B took longer. Wall is the median and inclusive
quartiles of 16 changes in the ratio of the two launch means per side.
A change must exceed the inclusive p90 of 32 absolute within-build repeat
percentages and agree in sign in at least 14 rounds. A conclusion needs
the same direction clearing in both series. CPU uses thread time and the
same pairing. Off CPU is the p90 share of wall time outside the thread.

## Reproduce

Run from the repository root with the three pins available. The [build
record](results/provenance.json) gives hashes and tool versions. Local
build directories can change library hashes. The linked inputs are clean
Git archives of 0.5.1 at `5e149f869710dfb71162c5af854c20e3ccb44cef`,
develop at `9b9ef1b2681ec9aebc3374159a8f3d1971f325e8` and the candidate
at `32f968b004caccd28e6f88721f99b8f3b7d089c2`. Subsequent test and
measurement files leave the release sources unchanged.

```sh
r=examples/bench-c-collections/shipped/slots/recovery
python3 -B "$r/recover.py" | diff -u "$r/tables.md" -
python3 -B "$r/boundary.py"
python3 -B "$r/jni.py"
python3 -B "$r/../series.py"
```

For a fresh run use x86-64 glibc Linux, Rust and Cargo 1.93.1, GCC 15.2,
Valgrind 3.26, Python 3, binutils, Kotlin 2.1.0 and Temurin 17.0.21.1.
Both release profiles use opt-level 3 including build dependencies.
C uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`. The two modern
links use identical generated files. All builds use the locked dependencies
from the [slot benchmark](../README.md#build-and-replay). Omit the first
`--offline` if needed to fetch missing crates. Allow JNI first use of a
shared host. Check the core and its sibling before each timed command.

```sh
out=$(mktemp -d)
export CARGO_BUILD_JOBS=4
python3 -B "$r/recover.py" --build "$out" --offline
bash "$r/check.sh" "$out"
bash "$r/boundary.sh" "$out"
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$r/jni.py" "$out" "$cpu"
python3 -B "$r/boundary.py" "$out" "$cpu"
python3 -B "$r/recover.py" --measure "$out" --cpu "$cpu"
python3 -B "$r/recover.py" --measure "$out" --cpu "$cpu"
for side in legacy develop candidate; do
    lib="$out/$side/libperftest_c.so"
    nm -SC "$lib" | grep storage_put_by_
    objdump -dC --no-show-raw-insn "$lib" | grep -A90 'storage_put_by_read.*>:'
    readelf -rW "$lib" | grep RELATIVE
done
```

The archived builds used four Cargo jobs on both references and three for
the candidate. The job count in the common metadata is the client build
environment. The candidate built concurrently with the two references,
which were built sequentially. The reproduction above builds all three
in sequence. `boundary.sh` modifies only disposable sources and saves
its own library before restoring the file. The release caller always
loads the copy saved by `recover.py` before the probes.

For the additional test in this PR, use the PR checkout with the same
dependency lock. The candidate pin predates the new test.

```sh
(
    set -eu
    mkdir "$out/review"
    git archive HEAD | tar -xf - -C "$out/review"
    cd "$out/review"
    cp "$out/develop.lock" Cargo.lock
    cargo test --locked --offline --release --config profile.release.build-override.opt-level=3 \
        --tests -p perftest-c -p perftest-flat -p prebindgen-c -p prebindgen-jni
    cargo test --locked --offline --release --config profile.release.build-override.opt-level=3 \
        --tests -p perftest-c -p perftest-flat -p prebindgen-c -p prebindgen-jni \
        -- --ignored naming_policy_headers_compile
)
```

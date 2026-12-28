# Discarding a vacant C read without a label

C callers can avoid clearing a row they will immediately overwrite.
After a successful `labelled_storage_get_into_uninit(s, &p)` for ID 55,
the [previous loop](../README.md) added 55 and called
`labelled_drop_payload(&p)` every time. With the [updated client's](../../../../../perftest-c/c/labelled_storage.h)
helper the loop adds the same ID and skips the external call when
`p.label` is null. A present label, even an empty string, still requires
one whole-record drop.

**The vacant loop without a label took 28.51% and 27.70% less time
than unchanged develop** in the [two quiet series](#host-and-replay).
Median time fell from 5.67 to 4.01 ns and from 5.55 to 4.00 ns. All
32 rounds favored the helper, beyond 8.42% and 8.88% repeat noise by
paired median. Both launch orders and thread time agree. Keeping the
candidate library fixed, switching from unconditional cleanup to the
helper reduced time by 27.67% and 27.75% across 32 faster rounds,
above 6.79% and 9.98% noise.

**The remaining gap to 0.5.1 is unresolved.** Against the original
`storage_get_into_uninit(s, &p)` loop, the candidate took 6.60% and
6.33% longer with null. Series 1 had 14 slower rounds but 13.18%
noise. Series 5 exceeded 4.59% noise but had only 13 slower rounds.
These measurements establish neither a repeatable loss nor parity.

The legacy conditional record-drop control with null cleared only
series 5 (+7.46% and +8.23%). Live replacement against legacy with
null was +12.39% and +11.96%, below noise both times. Both develop
controls and all text comparisons remain unresolved, including the
vacant comparison against develop with text (+1.20% and +0.62%).
See the [full tables](tables.md) for all 14 comparisons.

## When it is safe

The [source record](../../../../../perftest-flat/src/labelled_storage.rs)
contains an integer ID and sequence, a double, a boolean and an optional
boxed string. The [generated mirror](../../../../../perftest-c/generated/labelled.h)
represents the absent box by a null pointer. The [generated guard](../../../../../perftest-c/generated/labelled.rs)
owns only that box. The [Rust test](../../../../../perftest-c/src/labelled/owned.rs)
destructures the entire record and checks the four scalar types so a new
field requires revisiting this assumption even after regeneration.

Use [the helper](../../../../../perftest-c/c/retire_labelled.h) only after
a successful vacant read, after the last use of the row and its loans.
On null the scalars remain stale. Discard the slot or initialize it again
before reading it. Keep the general drop when the caller needs an emptied
record. The helper never releases an individual field. The ABI, destructor,
take and live replacement paths are unchanged. See the [migration example](../../../../../../docs/migration-0.6.md#c--replace-a-live-payload-or-initialize-a-vacant-slot).

## What was measured

[Paired tables](tables.md) report B relative to A. Positive means slower.
Each comparison has independent launches for null and for the 14 bytes
of `hello, payload`. The [runner](compare_reads.py) reuses the [cleanup client](../reads.c)
and its [sampler](../reads.py). On the candidate it substitutes the shipped
inline helper for the conditional loop's handwritten test. The original
vacant loop remains available on every build.

| Comparison | A | B on the candidate |
|---|---|---|
| legacy-vacant | 0.5.1 vacant read, conditional `string_drop(p.label)` | Vacant read and helper |
| develop-vacant | Develop vacant read, unconditional `labelled_drop_payload(&p)` | Vacant read and helper |
| same | Candidate vacant read, unconditional record drop | Vacant read and helper in the same executable |
| legacy-conditional | 0.5.1 vacant read, conditional `payload_drop(&p)` | Vacant read and helper |
| develop-conditional | Develop vacant read, conditional record drop | Vacant read and helper |
| legacy-live | `storage_get_into_init(s, &p)` | `labelled_storage_get_into_init(s, &p)` |
| develop-live | Develop live replacement | Same live replacement |

Every loop checks success before accessing the row and sums IDs to
55 times the call count. Live loops start with a matching row and
release only the final copy outside timing. Setup and teardown stay
outside the clocks. For the [same protocol](../README.md#timing-and-replay)
each series uses 16 rounds, 14 shuffled cases (seed 989), ABBA in even
rounds starting at zero and BAAB in odd rounds. After 100 warmups,
each process doubles batches through 50 ms, then times double that batch
for a nominal 100 ms. Time and allocation runs are separate.

A and B show median wall ns per call across 32 launches each. For each
round divide B's mean by A's mean, subtract one and multiply by 100.
Wall shows the median and inclusive quartiles. ABBA and BAAB give
order medians. CPU repeats the pairing on thread times. Off CPU shows
the inclusive p90 of 100 × (1 − thread / wall). Only wall time decides.
At least 14 rounds must agree with the sign, and the unrounded magnitude
of the median must exceed the inclusive p90 of 32 repeat differences
(100 × |second / first − 1| within side and round). Require the same
direction in both quiet series.

## Linked instructions

The [legacy](results/legacy.asm), [develop](results/develop.asm) and
[candidate](results/candidate.asm) disassemblies include the client loops,
exports, Rust getters and cleanup functions. The table gives loop starts and function
entries in hexadecimal, with offsets modulo 64 in parentheses.

| Location | Legacy | Develop | Candidate |
|---|---:|---:|---:|
| Live loop | 1990 (16) | 19a0 (32) | 19a0 (32) |
| Vacant loop | 1920 (32) | 1930 (48) | 1930 (48) |
| Conditional loop | 18b0 (48) | 18c0 (0) | 18c0 (0) |
| Live export | 13c40 (0) | 73e70 (48) | 73e80 (0) |
| Vacant export | 13d90 (16) | 73fa0 (32) | 73fb0 (48) |
| Live Rust getter | 15090 (16) | 8acd0 (16) | 8ace0 (32) |
| Vacant Rust getter | 151c0 (0) | 8ae00 (0) | 8ae10 (16) |
| Record drop | 134a0 (32) | 73670 (48) | 73680 (0) |
| String drop | 14630 (48) | unused | unused |

Legacy branches over the string drop at 1940 for null. Both modern
vacant loops call the record drop at 194e after every success. In the
candidate's conditional loop, the getter result is checked at 18cc,
the ID added at 18d4 and the pointer compared with zero at 18d7. The
branch at 18dc skips the call at 18e1 for null. The linked loop matches
develop's conditional control. The general drop still clears all five
fields before testing the old label at 736ac on the candidate.

The legacy exports check both input pointers. The modern exports save
two more registers and call Rust with a cold panic path. The live and
vacant calls resolve through GOT entries 517d0 and 517d8 on legacy,
d4168 and d4170 on develop, d4178 and d4180 on the candidate
(`readelf -rW`). Rust skips cloning a missing label. The modern builds
place the same getters 16 bytes apart. The same-library comparison
holds those addresses fixed, but loop placement and branches still
differ. The evidence measures whole loops and cannot price the
destructor, alignment or wrapper separately.

## Ownership and counts

The [checks](check.sh) compare generated files with each release's
snapshots. All six modern files matched on both builds. The optimized
smoke test, isolated `-DNDEBUG` storage client, 27 candidate and 26
develop Rust release tests and seven migration tests passed. Forcing
failure at each of the 15 seeded vacant reads in turn stopped the
isolated client at the getter check. The controls stopped on all
twelve forced absences.

A genuine absence preserves the live pointer and fields and every byte
of a poisoned vacant slot. The same slot handles null, empty and
nonempty labels repeatedly. Independent copies remain usable after
storage destruction. The [release probe](releases.c) intercepts the
general drop and counts frees after storage destruction. For null it
observed zero calls and frees. For empty and nonempty text it observed
one call each, freeing one and two blocks respectively. General drop
on null and take still clear all fields.

Every loop on each release, after 100 warmups and over 1,000 calls
in each of two fresh processes per series, had the following costs.

| Label | Allocations | Requested bytes | Reallocations | Frees |
|---|---:|---:|---:|---:|
| null | 0 | 0 | 0 | 0 |
| hello, payload | 2 | 38 | 0 | 2 |

C ASan and UBSan with leak detection passed against uninstrumented Rust
release libraries. Separate Valgrind 3.26.0 runs had zero errors and
balanced allocations and frees, 635 per measurement client and 142
for the isolated candidate with assertions disabled.

## Host and replay

The shared Intel Core i7-7700K ran the timings on logical CPU 3 on
28 December 2026. CPU 7 shares the core. Busy time excludes idle and
I/O wait. Load averages are for one, five and fifteen minutes.

| Raw timings and counts | UTC | CPU 3 busy | CPU 7 busy | Load before | Load after |
|---|---|---:|---:|---|---|
| [Series 1](results/series-1) | 14:10:16–14:15:06 | 100% | 5.72% | 2.66, 2.48, 2.30 | 1.73, 1.84, 2.05 |
| [Series 2](results/series-2) | 14:15:16–14:20:05 | 99.98% | 3.82% | 1.54, 1.79, 2.03 | 1.29, 1.45, 1.81 |
| [Series 3](results/series-3) | 14:30:39–14:35:30 | 100% | 4.08% | 1.23, 1.80, 2.04 | 1.29, 1.62, 1.90 |
| [Series 4](results/series-4) | 14:35:43–14:40:28 | 100% | 29.50% | 1.31, 1.61, 1.89 | 9.25, 4.12, 2.70 |
| [Series 5](results/series-5) | 14:46:47–14:51:39 | 100% | 2.66% | 1.39, 2.97, 2.73 | 1.77, 2.13, 2.42 |

An independent sampler on CPU 0 recorded cumulative ticks, load and
process counts about every two seconds. Only [series 1](results/host-1.csv)
and [series 5](results/host-5.csv) decide the comparison. The sampler
saw one build process at 14:17:36 UTC during [series 2](results/host-2.csv)
and at 14:31:00 during [series 3](results/host-3.csv). Both windows
were set aside before they finished. They also showed lower null-label
times against develop (−27.57%, −27.59%) and on one library (−27.41%,
−27.72%).

[Series 4](results/host-4.csv) overlapped Java and sustained build
activity. Its sibling was 29.50% busy and 243 launches spent over 1%
of wall time off CPU. The null-label median against develop was −28.26%
with 66.26% repeat noise. No comparison cleared the rule in this
contended window. All rounds are archived.

The two quiet windows had no sampled Java or build activity (Cargo,
rustc, cc1, cc1plus, clang, clang-21, ld or ld.lld). Short interruptions
remain possible. Ten launches in series 1 and three in series 5 spent
over 1% of wall time off CPU, with maxima of 27.02% and 26.00%.
The archive includes 4,480 timings and 180 allocation records.

[Provenance](results/provenance.json) records the toolchain, profiles,
artifact and input hashes, host samples at the boundaries and CSV hashes.
The builds used clean Git archives of [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef),
[develop](https://github.com/milyin/prebindgen/tree/faf1ef8dcdf49fd95e03d55edc06d68f6cf2818e)
and the [client change](https://github.com/milyin/prebindgen/tree/6ebce99084507b90754746e617f9065318938e0f).
The [subsequent target](https://github.com/milyin/prebindgen/tree/a81657869c872d82773e7c46ae27c92fdf0f78d5)
added only benchmark files under `shipped/slots`. The shipped sources
and bindings match the develop pin.

Each build used its own generated headers, locked dependencies, default features,
Rust and Cargo 1.93.1 and release opt-level 3 for the library and generator.
GCC 15.2 used `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only for 0.5.1 and `-L. -lperftest_c -Wl,-rpath,$ORIGIN -ldl`.
No forced placement. Build paths may affect hashes and addresses.
Use comparisons within this run, since the compiler distribution and
library placement differ from the [prior measurements](../README.md).

Replay from the repository root with all three pins available.

```sh
study=examples/bench-c-collections/shipped/slots/cleanup
python3 -B "$study/reads.py" | diff -u "$study/tables.md" -
python3 -B "$study/retire/compare_reads.py" | diff -u "$study/retire/tables.md" -
```

For fresh measurements use x86-64 glibc Linux with Git, tar, Python 3,
binutils, the compilers above, sanitizers and Valgrind. Omit `--offline`
to fetch missing crates. Select a quiet CPU and sibling before each
series, giving JNI first use of shared resources.

```sh
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$study/retire/compare_reads.py" --build "$out" --offline
bash "$study/retire/check.sh" "$out"
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$study/retire/compare_reads.py" --measure "$out" --cpu "$cpu"
python3 -B "$study/retire/compare_reads.py" --measure "$out" --cpu "$cpu"
```

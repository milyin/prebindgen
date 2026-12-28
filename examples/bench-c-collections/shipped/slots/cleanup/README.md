# C storage reads with the documented cleanup

C callers migrating a vacant read pay more when the row has no label.
For example, after a successful `storage_get_into_uninit(s, &p)` on
0.5.1 the caller adds ID 55 and skips `string_drop(p.label)` for null.
After `labelled_storage_get_into_uninit(s, &p)` the migrated caller adds
55 and calls `labelled_drop_payload(&p)` even for null. In the first
series the median rose from 3.75 to 5.53 ns per read. Timing only a
conditional drop misses most of the difference.

**Repeatable loss on upgrade.** The null-label vacant loop took
**48.10% and 47.27% longer** by paired median. It lost 31 of 32 rounds
and exceeded repeat noise (14.04% and 5.35%) in both series. Both
launch orders and thread time agree. No case added allocations.

**Within develop**, changing just the selected vacant loop from
conditional to documented cleanup raised the null-label median from
3.99 to 5.51 ns and from 4.01 to 5.56 ns. Paired changes were **+38.36%
and +39.41%**, above 9.20% and 9.11% noise, with all 32 rounds slower.
This locates a repeatable cost in the choice of caller loop on a fixed
library. It includes the extra call and field stores as well as a
different branch and [code placement](#instructions-and-placement).
It does not isolate a cost per store or explain the whole upgrade.

**Unresolved comparisons.** Live replacement with null lost 29/32
rounds (+12.15% and +12.23%). The null conditional control lost 32/32
(+8.58% and +8.15%). Both cleared the rule once, then fell below
second-series noise of 16.86% and 12.96% respectively. On legacy,
switching from conditional record cleanup to the original field
cleanup with null (+1.89% and +1.90%) cleared neither series. All
five text comparisons remain unresolved, including the documented
upgrade (−1.98% and −1.54%). See the [paired tables](tables.md)
for every comparison and order split.

## Host activity

Both series ran on logical CPU 3 of a shared Intel Core i7-7700K on
28 December 2026. CPU 7 shares the core. Busy time excludes idle and
I/O wait. Load averages cover one, five and fifteen minutes.

| Raw timings and counts | UTC | CPU 3 busy | CPU 7 busy | Load before | Load after |
|---|---|---:|---:|---|---|
| [Series 1](results/series-1) | 13:41:45–13:45:14 | 100% | 2.07% | 3.90, 5.20, 4.10 | 1.53, 3.39, 3.60 |
| [Series 2](results/series-2) | 13:45:21–13:48:50 | 100% | 2.43% | 1.49, 3.35, 3.58 | 1.28, 2.27, 3.10 |

An independent sampler on CPU 0 recorded load, cumulative ticks and
process counts about every two seconds in [series 1](results/host-1.csv)
and [series 2](results/host-2.csv). No Java or build process (Cargo,
rustc, cc1, cc1plus, clang, ld or ld.lld) appeared in the sampled
windows. Short interruptions still occurred. Six launches in the first
series and five in the second spent over 1% of wall time off CPU, with
maxima of 38.67% and 31.83%. Per-case p90 was at most 0.03%. Both
series retain all rounds, including these outliers. The archive has
1,280 timings and 48 count records.

## What the pairs compare

The [client](reads.c) seeds storage once by take with ID 55, sequence 5
and either a null label or the 14 bytes of `hello, payload`. Both sides
check success **before** reading the ID or releasing the row. This adds a
guard to the [original seeded loops](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L245-L272).
Each batch must sum to 55 times its call count. Setup, final checks and
storage destruction stay outside the clocks.

| Pair in [tables](tables.md) | A | B |
|---|---|---|
| live | `storage_get_into_init(s, &p)` | `labelled_storage_get_into_init(s, &p)` |
| vacant | `storage_get_into_uninit(s, &p)`, then `if (p.label) string_drop(p.label)` | `labelled_storage_get_into_uninit(s, &p)`, then `labelled_drop_payload(&p)` |
| conditional | Legacy vacant getter, then `if (p.label) payload_drop(&p)` | Develop vacant getter, then `if (p.label) labelled_drop_payload(&p)` |
| legacy | Legacy conditional loop | Legacy vacant loop |
| develop | Develop conditional loop | Develop vacant loop |

Live replacement starts with a matching live owner. The getter replaces
it on each success. C releases only the last row after timing, with the
original field cleanup or the [documented record drop](../../../../../docs/migration-0.6.md#c--replace-a-live-payload-or-initialize-a-vacant-slot).
The conditional pair repeats the [previous loop](../slots.c#L135-L146)
on these same libraries. Each of the last two pairs has **its own**
balanced launches of two loops in one executable against one library.
They measure how the caller choice affects the loop on each release.
Subtracting the percentages of two cross-release comparisons would
mix different baselines.

## Instructions and placement

[Legacy](results/legacy.asm) and [develop](results/develop.asm) contain
the linked timer loops, public getters, destructors and underlying Rust
getters. Addresses are hexadecimal link addresses. Parentheses give
offsets modulo 64 bytes. The loops are identified by their backward
branch targets. The other addresses are function entries.

| Location | Legacy | Develop |
|---|---:|---:|
| Live loop | 1990 (16) | 19a0 (32) |
| Vacant loop | 1920 (32) | 1930 (48) |
| Conditional loop | 18b0 (48) | 18c0 (0) |
| Live export | 9440 (0) | 4dcc0 (0) |
| Vacant export | 9590 (16) | 4ddf0 (48) |
| Live Rust body | a890 (16) | 614b0 (48) |
| Vacant Rust body | a9c0 (0) | 615e0 (32) |
| Record drop | 8ca0 (32) | 4d4c0 (0) |
| String drop | 9e30 (48) | unused |

All six loops test the getter result and branch to a cold assertion on
failure. Live has one indirect call and an ID add. Legacy vacant loads
the label at offset 32 and branches around `string_drop` at 1940 if
null. Develop vacant adds the ID at 1948 and calls the record drop at
194e on every success. The two conditional loops branch around their
record drops at 18d1 and 18e1. With text, both develop vacant loops
therefore call the same two functions. With null, the documented loop
still calls the destructor, which reads the label and zeros all five
fields before testing the saved label at 4d4ec. It skips both frees.

The legacy exports check both pointers before calling Rust. Develop
saves two additional registers and calls Rust with the panic path out
of line. The four indirect calls resolve through GOT entries 558b0 and
55fd0 on legacy, d85a8 and d8160 on develop (`readelf -rW`). Corresponding
Rust bodies have matching instruction sequences after ignoring branch
targets and RIP-relative addresses. Both skip cloning the string for a
null label. Only replacement checks the old slot for a label to free.

Placement differs even within a client. For example, the develop
conditional loop fits in one 64-byte line while vacant crosses a line.
The same-release pairs keep the getter and library placement fixed,
but caller placement, branching and argument setup still differ. The
results cannot assign a standalone cost to the destructor, its stores,
the getter wrapper or alignment.

## Ownership and counts

Each optimized client checks that absence preserves every live field
and the original label pointer. For vacant memory it compares only
the poisoned bytes. Replacing a live `"old"` label frees its box and
buffer once, including when the new label is null. Successful live
and vacant copies survive storage destruction. For text they have
distinct label pointers and retain length 14, including after dropping
the other copy. The C interfaces expose length only.

The [counter](../../../storage/counter.c) checks individual releases
outside timing. For steady state it counts 1,000 calls after 100 warmups
in two fresh processes per loop, label and release in every series.
All loops on both releases had the same counts per call.

| Label | Allocations | Requested bytes | Reallocations | Frees |
|---|---:|---:|---:|---:|
| null | 0 | 0 | 0 | 0 |
| text | 2 | 38 | 0 | 2 |

The runner compared each generated C header and Rust wrapper with Git.
All six generated develop files matched. All 26 develop release tests
and both optimized shipped clients passed. The measurement clients
reject `-DNDEBUG`. Forcing absence on seeded reads reached the expected
assertion in all 12 cases. C ASan and UBSan with leak detection passed
against the uninstrumented Rust release libraries. Separate Valgrind
3.26.0 runs each reported zero errors, 635 allocations, 635 frees and
16,328 bytes.

## Timing and replay

The [runner](reads.py) reuses the shipped build, slot clients' build
checks, process launcher and [paired calculation](../recovery/recover.py).
Each series shuffles ten cases in each of 16 rounds with seed 989.
Even rounds starting at zero use ABBA and odd rounds BAAB. Each launch
checks the loaded library, warms up 100 calls, doubles batches until
one takes at least 50 ms, then times double that batch. The target is
nominally 100 ms. Counters, memory tools and validation runs are separate.

A and B in the [tables](tables.md) are median ns per call over 32
launches each. For each round use 100 × (mean B / mean A − 1) on wall
ns per call. Positive means B took longer. Wall shows the median and
inclusive quartiles. ABBA and BAAB split the median by launch order.
CPU uses the same pairing on thread time. Off CPU is the inclusive p90
of 100 × (1 − thread / wall) over 64 launches.

Apply the [shipped rule](../../README.md#timing-protocol) separately
to each pair and label. At least 14 rounds must agree with the median
sign and the unrounded magnitude must exceed the inclusive p90 of
the 32 within-round repeats, 100 × |second / first − 1| for each side.
Only wall time decides. A repeatable difference must clear both quiet
series in the same direction. Smaller effects can remain unresolved.

[Provenance](results/provenance.json) records the release builds,
tool versions, artifact hashes and host readings. A clean archive of
[0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and one of [integrated develop](https://github.com/milyin/prebindgen/tree/faf1ef8dcdf49fd95e03d55edc06d68f6cf2818e)
used their own locked dependencies and generated headers. Both used
default features, Rust and Cargo 1.93.1 and release opt-level 3 for
library and generator. GCC 15.2 used `-std=gnu11 -O3 -fno-plt -Wall
-Wextra -Werror` with `-DLEGACY` only for 0.5.1 and the normal
`-L. -lperftest_c -Wl,-rpath,$ORIGIN -ldl` link. No forced placement.
The runner checks identical artifacts before and after each series.
Build paths can affect binary hashes.

Replay at the repository root with both pinned commits available.

```sh
slots=examples/bench-c-collections/shipped/slots
python3 -B "$slots/cleanup/reads.py" | diff -u "$slots/cleanup/tables.md" -
python3 -B "$slots/series.py"
python3 -B "$slots/recovery/recover.py"
```

For fresh runs use x86-64 glibc Linux, Git, tar, Python 3, the above
compilers, binutils, sanitizers and Valgrind. Omit `--offline` if the
locked crates need fetching. Check for a quiet core and sibling before
each measurement. Give JNI and the borrowed-write measurements first
use of a shared host.

```sh
study=examples/bench-c-collections/shipped/slots/cleanup
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$study/reads.py" --build "$out" --offline
bash "$study/check.sh" "$out"
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$study/reads.py" --measure "$out" --cpu "$cpu"
python3 -B "$study/reads.py" --measure "$out" --cpu "$cpu"
```

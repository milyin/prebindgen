# Two C subscribers on the same shipped libraries

A C subscriber can switch from `storage_callback_vec(s, handler)` to
`labelled_storage_callback_vec(s, handler)` and still sum IDs 0–15 to
120, with or without text. The earlier [ID sum](../ids/README.md) and
[weighted batch](../slots/forwarding/README.md) used different builds.
Here both clients load the same library on each side of the migration.

**Only the weighted subscriber showed a repeatable slowdown without
text.** Its paired wall time rose 18.55% and 18.11% in the two quiet
series. All 32 rounds were slower. With text, all 32 were faster and
time fell 21.46% and 22.60%. Both orders and thread CPU agree. Each
median exceeded its own p90 repeat noise.

**Both ID-only comparisons remain unresolved.** Without text, develop
took less time in 14 and 12 rounds out of 16. The paired medians
(−8.33% and −7.60%) were inside 14.93% and 16.20% noise. With text,
the medians were −8.18% and −7.40%, inside 9.23% and 9.29% noise with
13 faster rounds each. We found no repeatable loss for the original
subscriber. These measurements establish neither a gain nor parity.

The [tables](tables.md) show each order, CPU time, repeat noise and
host activity. Use [series 2](results/2) and [series 3](results/3).
Their four groups had 2.31–6.74% sibling activity on CPU 7 and at most
0.04% off-CPU p90 on CPU 3. A compiler started during [series 1](results/1),
with 38.69% sibling activity during the ID group. I kept that whole
series separately and repeated both groups. No launches were trimmed.
All 48 count samples gave **zero dispatch allocations, reallocations,
requested bytes and frees**.

The different results persist with the same libraries. These measurements
cannot isolate a generator cost. The C loops, inputs and code positions
differ. The [placement controls](../offsets/README.md) found no repeatable
unlabelled loss at either matched position. Subtracting these workloads
would mix subscriber work and layout with dispatch cost.

## What runs

| Subscriber | Row IDs | Text when present | Per batch without text | With text |
|---|---|---|---:|---:|
| [ID sum](../ids/ids.c) | 0–15 | `hello, payload` | 120 | 120 |
| [Weighted](../../storage/callbacks/dispatch.c) | 7–22 | `hello, row 00` | 2,312 | 4,080 |

Both unchanged clients seed 16 rows by shared slice, release the caller's
rows and labels, register once and dispatch to a live stack context.
Each row, label and slice is borrowed only during that callback. The ID
loop adds to a 64-bit sum. The weighted handler counts deliveries and
adds `(i + 1) * (id + label_length)` with zero length on null. The normal
weighted loop also resets its two counters once per timed sequence.
Both clients check totals outside the clock and release the handler once.

The ID client's separate audit checks every scalar, order, presence and
14-byte label length on two calls to each of two successive stores. The
first store is gone before the second call pair. The audit requires one
delivery per call and one context drop only on handler release. The timed
ID handler has a null drop callback. The weighted client's position-sensitive
sum checks order, with one delivery per dispatch and one context drop.
Neither client retains or frees any part of the borrowed slice.

## Linked code

The [address table](tables.md#linked-addresses-and-offsets-modulo-64)
gives virtual addresses and positions within a 64-byte line.
[Provenance](results/provenance.json) includes each linked callback,
exported entry, dispatch body and the GOT slot of the first call.
Both executables call the respective exported batch symbol. The entry
on A checks two pointers and the entry on B saves extra registers.
Their first calls use GOT offsets `0x55818` and `0xd8c08` respectively.
The corresponding relative relocations resolve to the Rust functions
at `0xa870` and `0x61490`. Both load a slice and the handler and tail
jump to the callback using identical instructions.

* On A, all 48 bytes of `on_payload_vec` match the callback I compiled
  from [0.5.1](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L59-L63)
  with its header and `cc -std=gnu11 -O3 -fno-plt -c`. Both linked loops
  add the ID, advance 40 bytes and store the sum. The first adds are
  at `0x16b0` and `0x16a0`. Neither tests the label nor calls a function.
* Both `batch` loops test the pointer, call the respective string length
  function on text and multiply even on null. The 34 bytes from the
  40-byte advance through the null path's back edge match. They start
  at `0x1d6e` and `0x1d7e`.

## Measurement and checks

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef).
B is [integrated develop](https://github.com/milyin/prebindgen/tree/46fa9e5d95e5ee3bfb2bd6513cf2de3a5870399d).
The [runner](batches.py) builds each once from a clean Git archive with
the shipped locks, default features and Rust 1.93.1. Both the generator
and library use release opt-level 3 without debug assertions. Both C
programs use GCC 15.2, `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only on A, their build's own header and the normal
`-I. -L. -lperftest_c -Wl,-rpath,$ORIGIN -ldl` link. No alignment changes.

The ID executable uses symlinks to the weighted build's header and
library. The runner verifies file identity and SHA-256 before and after
each group. It hashes the library reported by `dladdr` in each optimized
smoke run and checks the loaded file on each launch. Both subscribers
used library SHA-256 prefixes `38462aa9673c` on A and `89a505823099`
on B. Full hashes, tool versions, flags, locks, snapshots and checks
are in the provenance file. Embedded source paths can affect fresh hashes.

Each series runs the ID client then the weighted client. Before each
group, the runner waits for five seconds with at least 90% idle time
on both siblings and checks for Java and build processes. The group's
start and end counters include the separate Valgrind and count launches.
For this run I classified a whole series as quiet when each group had
at most 10% sibling activity and each case had at most 1% p90 off CPU.
These host checks are independent of the direction and repeat noise.
Keep all series and append another with the same builds if either group
was busy.
The [shipped sampler](../../storage/run.py) shuffles labels with seed
989 each round, using ABBA in even rounds starting at zero and BAAB in
odd rounds. Each fresh process warms up 100 times, doubles calls until
at least 50 ms, then times twice that many calls (nominal 100 ms).
Registration, teardown and checks stay outside timing.

Each [table](tables.md) row compares B with A **within one subscriber
and label setting**. A and B give median wall ns per batch over 32
launches each. Per round, average the two ns per batch for each side,
then compute 100 × (B / A − 1). The table gives the median and quartiles,
the two order medians and the corresponding thread CPU median. Off CPU
is the inclusive p90 of 100 × (1 − thread / wall). Noise is the inclusive
p90 of 32 same-build differences, 100 × |second / first − 1|. The
[shipped rule](../README.md#timing-protocol) requires 14 of 16 changes
to agree with the median sign and its magnitude to exceed noise. Require
both quiet series to clear in the same direction. An unresolved comparison
can still conceal a smaller gain or loss.

## Verification and replay

Both generated headers and Rust wrappers matched their pins. All six
develop snapshots matched and 27 release library tests passed. All four
optimized clients passed. In temporary copies, reversing batch IDs,
doubling delivery or cleanup counts, changing sums and recording an early
drop each triggered an assertion on both builds.

C ASan/UBSan with leak detection passed against the uninstrumented Rust
releases. Separate Valgrind runs had zero errors and balanced allocations
and frees. Whole-process counts were 167 on A and 161 on B for the ID
client, 89 and 85 for weighted. Dispatch counts use separate binaries
with a positive string allocation probe and 1,000 calls after 100 warmups,
in two processes per build, client, label and series.

From the repository root with both pinned commits available, verify the
build metadata and raw samples, regenerate the tables, then check the
two prior archives independently.

```sh
set -e
s=examples/bench-c-collections/shipped
python3 -B "$s/batches/replay.py" | diff -u "$s/batches/tables.md" -
python3 -B "$s/ids/compare_ids.py"
python3 -B "$s/slots/forwarding/compare_calls.py" | diff -u "$s/slots/forwarding/tables.md" -
```

For fresh runs use x86-64 glibc Linux with Git, tar, Python 3, Rust and
Cargo 1.93.1, GCC with sanitizers, binutils and Valgrind. Choose an
available quiet core and defer to JNI work. Omit `--offline` if the
locked crates need to be fetched.

```sh
set -e
d=examples/bench-c-collections/shipped/batches
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$d/batches.py" --build "$out" --offline
(
    cd "$out/callbacks/develop/source"
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)
cpu=3
python3 -B "$d/batches.py" --measure "$out" --cpu "$cpu"
python3 -B "$d/batches.py" --measure "$out" --cpu "$cpu"
python3 -B "$d/replay.py" "$out/results"
```

# Repeated C row transfers

C callers sending ID 42 and sequence 7 again can reuse both fields after
`storage_put_by_take(s, &p)` in 0.5.1. After
`labelled_storage_put_by_take(s, &p)` on develop, that same slot holds
zeroes and a null label. Sending it straight back would store ID 0 and
sequence 0. Rebuild the row before the next transfer.

**No repeatable loss.** With a null label, the cost of upgrading from
scalar reuse remains unresolved. The [paired changes](tables.md)
were −2.07% and −0.24%, below repeat noise of 7.74% and 15.90%.
Only 13 and 9 of 16 rounds favored develop. The second series split
by launch order. Median times were 13.75 versus 13.58 ns in the first
series and 13.45 versus 13.47 ns in the second.

**With text, the upgraded loop took 27.13% and 27.35% less time**,
winning all 32 rounds. The first median fell from 44.01 to 32.02 ns.
Neither workload added allocations.

The fresh-row control cleared the rule with and without text.
It took 20.17% and 20.05% less time without text, and 27.11% and
27.39% less with text. The null control starts from a costlier
legacy loop (17.11 and 17.00 ns). Its apparent 20% gain does not
carry over to the original reuse comparison. These are whole-loop
results. The control changes initialization, source checks and code
placement together. Subtracting the percentages cannot tell us the
cost of one assignment.

## What the caller does

The [client](take.c) sends the same row with either null or the 14 bytes
of `"hello, payload"`. Every text transfer includes creating a new Rust
owner. Never release a label after giving it to storage.

```c
// 0.5.1, with const char *text pointing to the literal or NULL
payload_t p = {42, 7, 3.5, true, NULL};
for (size_t i = 0; i < n; ++i) {
    if (text) p.label = string_new(text);
    storage_put_by_take(s, &p);
}
```

```c
// develop, with the same text
labelled_payload p;
for (size_t i = 0; i < n; ++i) {
    p.id = 42;
    p.seq = 7;
    p.value = 3.5;
    p.flag = true;
    p.label = text
        ? labelled_string_new((labelled_buffer){(const uint8_t *)text, strlen(text)})
        : NULL;
    labelled_storage_put_by_take(s, &p);
}
```

The **repeated** comparison follows the [original loop](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/c/perftest.c#L200-L213)
with one correction. Starting with null avoids overwriting an owned
label on the first refill. The **fresh** control creates a local row
and tests the source label after each transfer on both releases, as in
the [shipped harness](../driver.c#L130-L141). Both fresh loops here use the
same fields and text as the repeated loop. The original archive uses
a different row and 13 bytes of text.

Both loops replace an already populated row. Seeding, final readback,
result release and storage destruction stay outside timing. The sampler's
sum column is zero for writes. The client checks the final row in every
process. Separate checks read back consecutive transfers, including
replacement of a different row, two nulls, two text handles, present
empty strings and transitions between them. They verify every scalar,
presence and byte length, retain distinct results across replacement
and storage destruction, and recheck each before dropping it once.
The public API exposes label length only.

## Protocol

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [develop](https://github.com/milyin/prebindgen/tree/a81657869c872d82773e7c46ae27c92fdf0f78d5).
[PR 1210](https://github.com/milyin/prebindgen/pull/1210) landed
during collection. It changed read cleanup in C, documentation,
benchmarks and a Rust test behind `cfg(test)`. The shipped release
library sources used for take and the generated API stayed the same.
Both series keep the original B pin.

The [runner](transfers.py) uses the [shipped builder](../measure.py)
and [slot series](../slots/series.py) with the same executables in every
series. Each process warms up 100 calls, doubles the call count until
at least 50 ms, then times double that count. The nominal target is 100 ms.
[Raw samples](results) include calls, monotonic wall and thread CPU
nanoseconds. Each round shuffles four cases with seed 989 and launches
two processes per build, alternating ABBA and BAAB across 16 rounds.

The [shipped rule](../README.md#timing-protocol) uses the paired wall
change, 100 × (mean B / mean A − 1) using ns per call in each round.
The tables give separate build medians, the median paired change with
inclusive quartiles, both launch orders, sign agreement, repeat noise,
paired thread change and p90 off-CPU fraction. A series clears when
at least 14 rounds agree with the median's sign and its magnitude
exceeds the inclusive p90 of 32 same-build differences
(100 × |second / first − 1|). Require both series for a repeatable
result. An unresolved comparison cannot establish parity.

## Host activity

The two series ran on logical CPU 3 of a shared Intel Core i7-7700K.
CPU 7 shares its core. The sampler reads system load, CPU ticks and
Java and build process counts around each launch. Following the
[quiet runner](../slots/forwarding/quiet.py), it defers a new launch
for two seconds if it sees Java, a build or over 25% sibling activity
since the previous check. Every timed launch is retained. The
[paired tables](tables.md) report launch-only sibling activity.
The table below includes waits and setup. Busy time excludes idle and
I/O wait. Load averages are for one, five and fifteen minutes.

| UTC on 28 Dec 2026 | CPU 3 busy | CPU 7 busy | Load at start | Load at end | Host samples |
|---|---:|---:|---|---|---|
| 15:11:48–15:13:07 | 97.55% | 3.59% | 2.14 / 2.90 / 2.99 | 2.11 / 2.68 / 2.90 | [First](results/host-1.csv) |
| 15:13:07–15:14:34 | 91.10% | 4.06% | 2.11 / 2.68 / 2.90 | 1.55 / 2.34 / 2.76 | [Second](results/host-2.csv) |

CPU 7 was busy for 3.43% and 2.43% of launch time. The sampler
waited once in the first series and five times in the second. No launch
boundary sampled Java or build activity. Short bursts between samples remain possible.
The second null reuse comparison had 15.90% repeat noise despite low
sibling activity. We retained all 512 timings and 32 count samples.

## Reproduce

From the repository root with both commits available, replay the archive
and the earlier shipped comparison.

```sh
study=examples/bench-c-collections/shipped/take
python3 -B "$study/transfers.py" | sed -n '/^## Series 1/,$p' | diff -u "$study/tables.md" -
python3 -B "$study/../repeat.py"
```

For new measurements use x86-64 glibc Linux with one SMT sibling, Git,
tar, Python 3.10+, Rust, GCC with sanitizers, binutils and Valgrind.
We used Rust and Cargo 1.93.1, GCC 15.2, glibc 2.43 and binutils 2.46.
The [provenance](results/provenance.json) records tool versions, pins,
profiles, flags, hashes, checks and host samples. Both builds use clean
Git archives, the shipped lock snapshots and default features. The
modern lock includes the [workspace dependency](../README.md#build-and-verification)
used by the harness. Cargo builds `perftest-c` with `--release --locked`
and `--config profile.release.build-override.opt-level=3`. Omit
`--offline` on the build if the locked crates need downloading.
C uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror` with `-DLEGACY`
only for A. Link against the matching header and library with
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`. Paths embedded by the
compiler can affect artifact hashes.

```sh
study=examples/bench-c-collections/shipped/take
out=$(mktemp -d)
CARGO_BUILD_JOBS=3 python3 -B "$study/transfers.py" --build "$out" --offline
bash "$study/check.sh" "$out"
taskset -pc $$
lscpu -e=CPU,CORE,ONLINE
cpu=3
python3 -B "$study/transfers.py" --measure "$out" --cpu "$cpu"
python3 -B "$study/transfers.py" --measure "$out" --cpu "$cpu"
```

Choose an allowed quiet physical core after building. The runner pins
the process and children and uses the same CPU for subsequent series.

## Linked instructions and placement

[Legacy](results/legacy.asm) and [develop](results/develop.asm) contain
`objdump -dw` output for the timed loops, public take and string
constructor, and Rust storage implementation. Each cell below gives a
hexadecimal address in the linked image and the decimal offset modulo
64. Loop entries are the targets of the backward branches.

| Location | A | B |
|---|---:|---:|
| Repeated function | 19f0 / 48 | 19d0 / 16 |
| Null loop | 1a20 / 32 | 1a00 / 0 |
| Null take call | 1a2a / 42 | 1a28 / 40 |
| Text loop | 1a40 / 0 | 1a40 / 0 |
| Text constructor call | 1a4b / 11 | 1a66 / 38 |
| Text take call | 1a5b / 27 | 1a76 / 54 |
| Fresh function | 1a80 / 0 | 1a90 / 16 |
| Null loop | 1ac0 / 0 | 1ad0 / 16 |
| Null take call | 1aee / 46 | 1afe / 62 |
| Text loop | 1b30 / 48 | 1b40 / 0 |
| Text constructor call | 1b37 / 55 | 1b4c / 12 |
| Text take call | 1b67 / 39 | 1b7c / 60 |
| Library string constructor | 9f20 / 32 | 4e740 / 0 |
| Library take entry | 9ba0 / 32 | 4e480 / 0 |
| Rust storage function | a750 / 16 | 61370 / 48 |

In A's repeated null loop GCC increments the counter, passes the same
two pointers, calls take, compares and branches. The text loop stores
only the new pointer at `1a57`. In B the explicit assignments write
directly into the slot. The null path writes the value, ID, sequence,
flag and null pointer at `1a04`, `1a0e`, `1a15`, `1a1c` and `1a20`.
The text path writes the four scalars, passes length 14 with the
buffer, and writes the new pointer at `1a72`. Neither repeated loop
tests the source in the timed body. Both fresh loops store all fields
and compare the label with zero after take.

The [old conversion](https://github.com/milyin/prebindgen/blob/5e149f869710dfb71162c5af854c20e3ccb44cef/examples/perftest-c/generated/perftest.rs#L157-L170)
clears just the pointer at `9bd5`. The [new conversion](../../../perftest-c/generated/labelled.rs#L1082-L1109)
clears five fields at `4e4a3` through `4e4bd`. In these binaries
`readelf -rW` resolves the take calls through slots `55f08` and
`d8530` to the Rust functions above. A also checks both incoming
pointers. The two wrappers move the row differently, the text
constructors use different interfaces, and the linked offsets differ.
These observations explain the work included in the comparison.
They cannot isolate the time for the stores, establish a placement
effect or assign a difference to the generator.

## Ownership and counts

A separate `-DCOUNT` executable links the [glibc counter](../../storage/counter.c).
The untimed checks count the new array and label, release of the previous
array and label, allocation of each independent readback and release
of the final storage and each result. A present empty label has a box
and no byte buffer. After warmup, two new processes per case and build
each count 1,000 replacements per series. Every process found one
40-byte allocation with null or three allocations totalling 78 bytes
with text (40 + 24 + 14). Frees matched and reallocations were zero.

The runner compared each generated header and Rust wrapper with Git.
[Additional checks](check.sh) compared all six modern snapshots and
ran both optimized shipped clients and 26 passing develop release
tests. The original C executable served only as a smoke test because
of the initial text allocation. For the new transfer clients, C
ASan/UBSan with leak detection passed against uninstrumented Rust
release libraries. Separate Valgrind 3.26.0 runs of the optimized
clients reported zero errors and 873 allocations and frees on each
side. The timing executables omit the counter and sanitizers.

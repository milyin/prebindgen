# Reproduce the two-row comparison

C subscribers that publish a running sum need to account for every row in
order. The original loop updates once per iteration. The trial processes
two rows per iteration with a single-row tail. With unlabelled IDs 7 and 8,
both loops update the sum to 7, then 23.

## Build and check

Run from this directory on x86-64 Linux. Use the
[query comparison's exact release recipe](../query/method.md#build), with
an empty absolute directory whose name occupies 86 bytes in `ROOT`, the
documented Rust and C toolchain, and the dependencies in the cache.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3 RUSTUP_TOOLCHAIN=1.93.1
python3 -B ../query/release.py check --fetch
python3 -B ../query/release.py check
python3 -B ../query/release.py build
python3 -B ../query/clients.py prepare
python3 -B ../query/audit_query.py --links-only "$ROOT/run/results"
python3 -B two_rows.py prepare
python3 -B audit_two_rows.py --links-only "$ROOT/run/two-rows"
```

With a populated cache, start with the offline check. The release builder
compiles ordinary 0.5.1 and the ordinary query merge at both 106 and 119
source bytes. It compares generated bindings against Git, including all
six files on the query merge. The query client helper checks the heap
writer, control writer, ID subscriber and original weighted subscriber
using those same four release files. Its own [archived timings](../query/tables.md)
are the unchanged upgrade comparison and remain independently replayable.

The two-row preparation takes the original executable from the query build.
For the trial it replaces only the loop in the original C source and
compiles the result using the same options. The trial uses the same
header, Rust bindings and library as its original control. The prefix
checker instruments each assignment in a separate executable. It compares
each observed sum to a table of expected prefixes, starting from the sum
before the delivery. It covers empty storage and replacement with an empty
batch, single and odd lengths, both 16-row label kinds and mixed label
lengths. It dispatches each case three times after dropping caller rows
and freeing their array. It requires one context drop, totals 2,312 and
4,080 per full delivery, and zero allocations with separate counters.
The allocator probe confirms the counters intercept Rust allocations.
All prefix checks run with optimization, separately with ASan and UBSan
with leak detection, and separately with the allocator counters.

Each timed launch verifies the actual library file by `dladdr` and file
identity. Preparation checks it for each prefix and original control
executable as well. The sampler freezes source, executable, library and
binding hashes around each attempt. The [archive](results) records the
linked C callback, exported Rust entry and Rust dispatch instructions.
Replay rechecks the original against the query archive and verifies the
trial's step, label call sites and stores. The link summaries include
addresses and offsets modulo 64.

## Measure

All timed launches used the prepared binaries and sampler from
[the checkpoint revision](https://github.com/milyin/prebindgen/commit/e47ccc2cafa5bb2e89ffdd52c7a09784646fdbae).
The resumed run verified the recorded inputs and binary hashes before
collecting the remaining series.

Give Java and Kotlin first use of the host. Once the host is available,
use the same free SMT core for every C attempt. The example uses logical
CPU 3 and its sibling CPU 7. The sampler resumes recorded attempts on
the same binaries, input files and CPU.

```sh
python3 -B two_rows.py sample --cpu 3
python3 -B audit_two_rows.py "$ROOT/run/two-rows"
```

The pair names put the reference first.

| Pair | Reference | Compared subscriber |
|---|---|---|
| `legacy-loop` | 0.5.1 original | 0.5.1 two-row |
| `develop-loop` | Query original | Query two-row |
| `trial-upgrade` | 0.5.1 two-row | Query two-row |
| `caller-upgrade` | 0.5.1 original | Query two-row |

Each attempt runs the [query schedule](../query/method.md#collect) with
`6 16 LABEL 100`. The two labels are shuffled using seed 989 in each
of 16 rounds. Even rounds run ABBA and odd rounds run BAAB. Each launch
warms up, doubles until its calibration reaches 50 ms, then times twice
that many calls. Counters run in separate processes before timing.
Both logical siblings must be below 10% busy over the preceding five
seconds. Exclude the whole series if the unmeasured sibling is at least
10% busy during the series. Retain every completed attempt, with raw wall
and thread times, verification sums, counters and host ticks.

For decisions, average the two wall times per call on each side per round
and calculate its paired change. Each of two quiet series must have at
least 14 agreeing signs and a median magnitude strictly above its repeat
p90. Both must agree in direction. The replay uses the unrounded values
and prints both launch orders and the thread CPU comparison. Use
`--attempts-only` for an incomplete archive. It verifies all attempts
recorded in the archive and withholds paired decisions.

## Replay the archive

```sh
python3 -B audit_two_rows.py --links-only | diff -u links.md -
python3 -B audit_two_rows.py | diff -u attempts.md -
(cd ../query && python3 -B -m unittest -q test_query)
python3 -B ../query/audit_query.py | diff -u ../query/tables.md -
```

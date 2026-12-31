# CPU activity around 16-row slice writes

C callers replacing 16 rows need to know whether the ordinary upgrade
still costs about five nanoseconds per write. The release review saw
48.02 ns with `storage_put_slice(s, batch, n)` and 52.74 ns with
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
in its first qualifying unlabelled series. A quiet average can hide a
burst on the sibling during only one release's launches. This comparison
requires quiet across every four-launch interval before a whole series
can contribute to a direction. [Release review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)

## Why check each interval

In the [archived query replay](interval-history.md), 119-byte control
attempt 2 had an average of 4.86% busy on the sibling and passed the
prior rule. In null round 12 it was busy for 27 of 89 ticks (30.34%).
The two 0.5.1 launches rose from 51.04 to 97.60 ns per write. The new
rule excludes the entire attempt, including all text launches.

Across the eight original eligible writer series, at least one side
varied by more than 10% in 10 of 13 null groups with a busy sibling and
in 12 of 115 quieter groups. The group boundaries use both labels in
recorded order before this null-only count. The association leaves other
causes of repeat variation open. All eight original write decisions
remain inconclusive in the [query report](README.md).

## Fresh collection progress

The four complete attempts so far produced one eligible series. The
106-byte heap series averaged 2.63% busy on the sibling and peaked at
7.55%. The null change was +0.27% with repeat p90 of 2.77%. The text
change was −0.61% with repeat p90 of 11.17%. The two-series comparison
remains pending.

| Source bytes | Caller | Complete attempts | Whole series eligible | Every interval eligible |
|---:|---|---:|---:|---:|
| 106 | Heap | 3 | 1 | 1 |
| 106 | Embedded array | 1 | 0 | 0 |
| 119 | Heap | 0 | 0 | 0 |
| 119 | Embedded array | 0 | 0 | 0 |

The three excluded attempts exceeded the whole-series limit. Repeated
quiet-start failures paused collection. Continue with the same prepared
builds, CPU 2 and sibling CPU 6 in the [reproduction guide](interval-method.md).
The [partial replay](interval-tables.md) keeps the excluded samples and
shows both eligibility rules on each attempt.

## Frozen inputs and checks

The fresh run rebuilt the two query pins with the repaired lock, then
froze each linked library and client for collection. The rebuilt library
file hashes differ from the archive. The generated bindings, call sites,
entry and helper addresses, and normalized 604-byte writer bodies match
the archive. The writer addresses have the same offset within each
pair, 16 bytes modulo 64 at source length 106 and 32 at 119. All measured
launches checked the identity of the loaded library.

The four builds passed the original optimized and ASan/UBSan clients
with leak detection, including caller release, copied rows and clearing.
Separate counter runs confirmed balanced 0, 1 and 33 allocations for
empty, null and text writes on both releases. The [raw evidence](interval-results)
includes the hashes, positions, counts, sibling ticks, wall times and
thread times. The [reproduction guide](interval-method.md) lists the build,
collection and replay commands.

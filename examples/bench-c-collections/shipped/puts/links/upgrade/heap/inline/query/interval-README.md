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

The fresh archive contains 13 complete attempts and 2 qualifying series.
In the resumed 106-byte embedded-array collection, attempt 2 averaged 7.60% busy on the sibling,
and text round 4 reached 48 of 115 ticks (41.74%). Attempt 3 averaged 9.71%, and null round 11
reached 64 of 110 ticks (58.18%). The prior rule admitted both attempts. The four-launch rule
excluded both complete series for both labels.

The latest two 119-byte heap attempts averaged 17.95% and 15.81% busy
on the sibling, with peaks of 59.66% and 61.34%. Both rules excluded
both attempts.

| Source bytes | Caller | Complete attempts | Whole series eligible | Every interval eligible |
|---:|---|---:|---:|---:|
| 106 | Heap | 3 | 1 | 1 |
| 106 | Embedded array | 7 | 4 | 1 |
| 119 | Heap | 3 | 0 | 0 |
| 119 | Embedded array | 0 | 0 | 0 |

Positive wall change means slower on the query merge. Each row describes one eligible attempt.
A direction across the upgrade needs two qualifying attempts with the same direction.

| Source bytes | Caller | Attempt | Label | Wall change | Repeat p90 | Agree | Attempt result |
|---:|---|---:|---|---:|---:|---:|---|
| 106 | Heap | 3 | null | +0.27% | 2.77% | 10 | Inconclusive |
| 106 | Heap | 3 | text | -0.61% | 11.17% | 9 | Inconclusive |
| 106 | Embedded array | 7 | null | +0.29% | 17.41% | 9 | Inconclusive |
| 106 | Embedded array | 7 | text | -0.63% | 2.96% | 12 | Inconclusive |

Six qualifying series are still needed. The [partial replay](interval-tables.md)
retains all complete attempts and shows both eligibility rules. Continue with the
same prepared builds, CPU 2 and sibling CPU 6 in the [reproduction guide](interval-method.md).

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

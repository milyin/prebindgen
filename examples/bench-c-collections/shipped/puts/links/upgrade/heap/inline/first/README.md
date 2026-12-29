# Cloning the optional label before copying a row

Cloning the optional label first reduced the work of copying 16
unlabelled rows for C callers. It sped up some writes and slowed
others. In the first quiet 106-byte control series, `storage_put_slice(s, batch, n)` took 49.41 ns
on 0.5.1. On develop,
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
took 53.03 ns with the existing writer and 41.16 ns with the trial.

**The trial loses against develop on the 119-byte control and leaves
106-byte control recovery unresolved.** In the series above the
trial beat 0.5.1 in 13 of 16 rounds. The paired change of −17.22% was smaller
than 28.82% repeat variation. Against unchanged develop all 16 rounds
favored the trial, but the 23.19% reduction was also below repeat
variation (30.21%). [The decision rule](https://github.com/milyin/prebindgen/issues/1241)
requires both quiet series to clear. The shared writer stays unchanged.

The second qualifying control series also fell below repeat noise
against 0.5.1 (16.62% versus 20.24%). Against develop, only that
second series cleared. The [earlier control losses](../README.md#results)
of 7.42% and 7.05% on unchanged develop and the
[independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
still stand. In this run the unchanged 106-byte control lost by
7.81% and 6.97%, with only the second series clearing.

## Results

Paired changes for 16 unlabelled rows in the two quiet series.
Positive means slower on the right. **Bold** means both series
cleared in the same direction. All other comparisons are unresolved.
See [full tables](tables.md) for both label cases, wall and thread
times, order splits, repeat variation, activity and exclusions.
The tables call 0.5.1 `legacy` and the disposable trial `first`.

| Source bytes | Caller | Quiet series | 0.5.1 → develop | 0.5.1 → first | Develop → first |
|---:|---|---|---:|---:|---:|
| 106 | Heap | 2, 3 | +5.71 / +4.90% | **−17.96 / −17.36%** | **−22.25 / −21.51%** |
| 106 | Control | 4, 6 | +7.81 / +6.97% | −17.22 / −16.62% | −23.19 / −22.67% |
| 119 | Heap | 1, 2 | −15.61 / −17.64% | −8.40 / −9.60% | +9.60 / +9.67% |
| 119 | Control | 1, 2 | **−16.67 / −17.59%** | **−9.69 / −9.80%** | **+7.84 / +9.39%** |

**A new loss at 119 bytes.** The unlabelled control took longer
than develop in all 32 quiet rounds. The increases of 7.84% and
9.39% exceeded 7.22% and 4.11% repeat variation. Both modern
builds still beat 0.5.1 there. The heap caller also took longer
than develop in 31 of 32 rounds, but the second series fell just
below repeat variation (9.67% versus 9.97%).

**A gain at 106 bytes for the heap caller.** The trial beat both
baselines in every quiet round. That result cannot settle the
control comparison. No text comparison cleared twice.

The [raw results](results) retain 2,496 launches and 234 counter
rows from all 13 attempts. Five series exceeded the sibling activity
cutoff, one for the 106-byte heap caller and four for its control.
The eight qualifying series had 0.86–8.91% sibling activity.
Here develop means [the task pin](https://github.com/milyin/prebindgen/commit/a8c2a099cbc17bd773529deb0e41b798a22a2c54).
The later reserved-push study and declaration changes are outside
these frozen builds.

## Where the work went

[The trace](tables.md) follows the second heap replacement through the
Rust writer and both new helpers. Each column includes 16 old owners.
Counts matched at 106 and 119 source bytes.

| Unlabelled replacement | Develop | Label first |
|---|---:|---:|
| Clone instructions per row | 26 | 17 |
| Stack accesses per clone | 6 | 1 |
| Conditional jumps per clone | 3 | 2 |
| Cleanup instructions per old row | 6 | 6 |
| Setup, transition and return | 63 | 132 |
| Total instructions | 575 | 500 |
| Total stack accesses | 123 | 71 |
| Calls | 3 | 5 |

On [develop](results/106/develop.txt), the writer saves ID,
sequence and flag at +0xbb, +0xc4 and +0xd3, then reloads them
at +0x76, +0x80 and +0x90. It compares the position with the
end at both +0xa6 and +0xaf. In the [trial](results/106/first.txt)
the writer calls `Vec::from_iter` at +0x1c, which calls `Map::fold`
at +0xb7. The fold loads the label at +0xb2 and branches at +0xb9.
Both paths load the four scalar fields at +0x73 through +0x84,
after resolving the label. The remaining stack access per null clone
compares the loop counter with a saved bound at +0xab.

Counting only the trial writer would give 135 instructions.
`from_iter` adds 53 and `fold` adds 312. The 144 instructions
saved across 16 clones outweigh 69 extra fixed instructions.
Cleanup still costs one vector deallocation and six loop
instructions per unlabelled row. For text the total falls from
1,023 to 900. These counts include calls but exclude the time
and instructions inside common allocation, string clone and
deallocation routines. Code also moved. The counts cannot
attribute any time difference to a particular instruction.

## Ownership and cleanup

The caller continues to lend the array. [The candidate](build_first.py)
uses an exact-length slice iterator and collects fresh records before
replacing storage. The derived clone and all other writers stay intact.
The generated C entry still calls the writer with a direct loan and
catches panics. All six C header and Rust outputs matched the tracked
files on both modern builds at each length.

The [heap client](../../heap.c) and [ownership checks](../../../ownership.c)
passed optimized and under ASan/UBSan with leak detection against
release Rust. They exercise empty and mixed input, reuse, independent
ordered snapshots after input release, replacement, clearing and
cleanup after storage destruction. Empty, unlabelled and text writes
balanced 0, 1 and 33 allocations respectively with no reallocations.
Both callers requested 640 bytes for unlabelled rows. Text raised
that to 1,248 bytes on the heap caller and 1,232 on the control.

[Additional untimed checks](check_clients.py) passed on both modern
builds at both lengths. They cover ID 55 with both cleanup policies,
ID 7 with conditional cleanup, take and the ID-only and weighted
subscribers. The ID 55 counters balanced zero allocations for null
and two for text. Neither subscriber allocated. Since the required
write recovery was unresolved, this trial stopped before timing
other C operations or running a new JVM campaign. The previous
[read](../singles/README.md) and [JNI](../jni/README.md) measurements
tested a different candidate, the inline hint.

[Build, trace, test and replay instructions](method.md)

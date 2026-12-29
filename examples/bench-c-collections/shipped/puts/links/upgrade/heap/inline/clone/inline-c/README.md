# C reads and 16-row writes with the inline label-first clone

Copying the label first sped up batch writes but slowed single
reads for C callers. With one inline hint, the earlier read loss did
not repeat. In the first 106-byte series, reading unlabelled ID 55
with `storage_get(s, &p)` and `payload_drop(&p)` took 8.16 ns on
0.5.1. With `labelled_storage_get(s, &p)` and
`labelled_drop_payload(&p)` it took 4.61 ns on pinned develop and
4.14 ns with the hint. The result still belongs to the caller.

On those same libraries, an unlabelled heap replacement took 48.41 ns
with `storage_put_slice(s, batch, n)` on 0.5.1. With
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
it took 51.14 ns on develop and 36.29 ns with the hint. Both 106-byte
callers beat both baselines twice. The 119-byte gains also held.
Text writes and all read comparisons with develop remain unresolved.

The 106 and 119 bytes measure the absolute source directory name.
The [tables](tables.md) call the one-method hint **trial**. Develop
means [the comparison pin](https://github.com/milyin/prebindgen/commit/e8eb363dbeeb89c628245961915b66d32c1f45b2).
The percentages below give paired changes in the first and second
qualifying series. Negative is faster. A direction needs at least 14
of 16 agreeing signs and magnitude above repeat p90 in both series.

## Single reads

Every unlabelled loop beat 0.5.1 at both lengths. With text, four
of six comparisons against 0.5.1 improved. The 106-byte ID 7 and
119-byte conditional ID 55 comparisons with text remain open.
The 119-byte full text result was close in the second series, with
a 12.25% reduction against 12.21% repeat variation.

| Source bytes and unlabelled caller | Hint vs 0.5.1 | Hint vs develop |
|---|---:|---:|
| 106, ID 55 full | −48.77% / −49.08% | −9.96% / −10.00% |
| 106, ID 55 conditional | −66.15% / −66.28% | −14.74% / −15.33% |
| 106, ID 7 conditional | −59.61% / −59.64% | +1.56% / +1.93% |
| 119, ID 55 full | −48.89% / −47.80% | −9.58% / −9.46% |
| 119, ID 55 conditional | −66.37% / −65.49% | −15.58% / −13.47% |
| 119, ID 7 conditional | −65.12% / −65.39% | −10.16% / −12.93% |

All twelve read comparisons with develop remain unresolved. For
example, unlabelled ID 55 with full cleanup was faster in 16 of 16
rounds in the first 106-byte series. Its 9.96% reduction fell below
10.73% repeat variation. The second series cleared. The separate ID 7
control went the other way at 106 bytes, with only 12 and 13 agreeing
signs for null. A lack of repeatable loss does not prove equal speed.

## Replacing 16 rows

| Source bytes and unlabelled caller | Hint vs 0.5.1 | Hint vs develop |
|---|---:|---:|
| 106, heap | −25.22% / −24.59% | −29.10% / −28.69% |
| 106, control | −25.08% / −25.50% | −30.00% / −30.82% |
| 119, heap | −25.12% / −24.81% | −9.72% / −9.36% |
| 119, control | −25.92% / −25.15% | −10.68% / −9.24% |

The 106-byte gains directly recover the earlier [write
loss](../../integrated/README.md). In this run develop again took
longer than 0.5.1 on both callers, but each increase cleared in
only one series. The direct comparisons of the hint with each
baseline are the evidence for recovery.

The 119-byte gains also held against both baselines. The second
qualifying heap reduction against develop cleared narrowly at 9.36%
against 8.96% repeat variation. **All text writes remain unresolved.**
The first 106-byte control series with text improved over develop,
but the second change of −2.70% was smaller than 7.26% repeat variation.

The [read](archive/reads) and [write](archive/results) records retain
4,032 launches across 17 attempts. All eight read series qualified
before timing writes. The [second 119-byte heap attempt](archive/results/119/heap/2/host.csv)
had 30.72% sibling activity. It is included in the tables and excluded
from the decisions. Attempts 1 and 3 qualified for that caller.

## What changed in the linked code

The [earlier read study](../reads/README.md) found a separate 187-byte
clone called at getter +0x1c. In this disposable build the only further
source change is `#[inline]` on that method. The symbol disappears.
The getter grows from 416 to 499 bytes and tests the label itself. The
[106-byte null path](archive/reads/106/trial-single-0.txt) jumps over
allocation at 0x73c41. The [119-byte text path](archive/reads/119/trial-single-1.txt)
enters the allocation and String clone calls. All text paths drop the
result, freeing the buffer and the 24-byte owner.

| Getter call to next call | 0.5.1 | Develop | Previous trial | With hint |
|---|---:|---:|---:|---:|
| ID 55 full, null | 75 | 58 | 87 | 54 |
| ID 55 conditional, null | 67 | 45 | 74 | 41 |
| ID 7 conditional, null | 67 | 44 | 73 | 40 |
| ID 55 full, text | 100 | 84 | 110 | 77 |
| ID 55 conditional, text | 102 | 86 | 112 | 79 |
| ID 7 conditional, text | 102 | 85 | 111 | 78 |

These instruction totals agree across both source lengths. The
previous trial column is from its [archived traces](../reads/tables.md).
The paired timings here compare only the new links. There is no direct
timing pair with the previous trial.

The Rust writer still uses `payloads.to_vec()`. Its 556 bytes at
[0x8a6d0](archive/results/106/trial.txt) and
[0x8a720](archive/results/119/trial.txt) match the earlier
[write trial](../README.md) after accounting for relocated addresses.
The second unlabelled replacement executes 495 writer instructions
with 43 stack accesses, down from 575 and 123 on develop. Including
the C entry gives 509 against 589 instructions. With text the totals
including the entry are 909 against 1,037. Allocator and String clone
internals are excluded. Both placement and instructions change, so the
timings cannot assign a cost to the removed call.

## Independent copies and cleanup

All six releases passed the optimized and ASan/UBSan C checks with
leak detection. Missing reads produced no rows or drops. Independent
results survived replacement, destruction of storage and release of
other snapshots. The write checks covered input reuse, mixed labels,
order, caller release and empty clearing. Both ABIs have 40-byte rows
with 8-byte alignment and label offset 32.

Both counter modes balanced allocations and frees. Null reads made
none. Text reads made two, totaling 38 bytes for ID 55 and 37 for
ID 7. Empty, unlabelled and text writes made 0, 1 and 33. The vector
requested 640 bytes. With text the total was 1,248 bytes on heap and
1,232 on control. Optimized counters found no reallocations. See
[106-byte checks](archive/results/106/checks.json),
[119-byte checks](archive/results/119/checks.json) and the [method](method.md).

This experiment leaves shared source unchanged. The results apply
to the tested C calls and links. The [Kotlin comparison](../hint/README.md)
used the same hinted tree and found losses against develop on mixed
take and borrowed writes with text. These C results cannot resolve
those losses or establish performance for other users of Clone.

# Label-first Clone with the ordinary slice writer

C callers reusing 16 unlabelled rows paid a [write penalty](../integrated/README.md)
on the 106-byte build. Cloning the label first recovered that loss for
both the heap and control callers in this trial.
In the first quiet heap series, `storage_put_slice(s, batch, n)` took
50.04 ns on 0.5.1. With
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`,
develop took 52.91 ns and the trial took 35.86 ns. Storage still owns
an independent copy and the caller can reuse its array.

## Paired results

The table shows median percentage changes in round means for **unlabelled**
writes in the two qualifying series. Negative means faster on the
right. **Bold** means both series cleared the decision rule in
the same direction. The example above uses launch medians.

| Source bytes | Caller | 0.5.1 → develop | 0.5.1 → trial | Develop → trial |
|---:|---|---:|---:|---:|
| 106 | Heap | +5.77 / +6.38 | **−28.22 / −26.25** | **−32.13 / −31.17** |
| 106 | Control | +7.21 / +8.05 | **−27.84 / −27.14** | **−33.53 / −31.97** |
| 119 | Heap | **−17.28 / −16.93** | **−24.62 / −24.60** | **−9.16 / −8.90** |
| 119 | Control | **−17.54 / −18.12** | **−25.12 / −25.33** | **−9.30 / −8.66** |

The trial beat both baselines in all 32 qualifying unlabelled rounds
for each 106-byte caller. The second heap series barely cleared
against 0.5.1. The 26.25% reduction exceeded 26.09% repeat variation.
In this campaign the 106-byte develop increases against 0.5.1
did **not** exceed repeat variation. The earlier loss remains a
separate observation.

At 119 bytes the unlabelled trial gained against both baselines on
both callers. Its first control series against develop cleared with
14 agreeing signs and a 9.30% reduction against 8.25% repeat variation.
Both launch orders and thread CPU times support the unlabelled gains.

**No new loss cleared. All text comparisons remain inconclusive.**
For example, the trial beat develop in all 16 text rounds of the
second 106-byte control series, but the 3.54% reduction was below
5.72% repeat variation. Absence of a measured loss cannot establish
parity.

All ten attempts are in the [archive](results), including 1,920
launches and 180 counter rows. CPU 3 on the shared i7-7700K ran the
series sequentially. The first two 119-byte heap attempts had 95.56%
and 24.98% sibling activity and were excluded in full. CPU 7 was
0.86–8.68% busy over the eight qualifying series. Short interruptions
remain possible.

## What changed in the linked code

The [trial](build_clone.py) replaces the derived Clone with an explicit
implementation without an inline hint. It clones the optional boxed String first,
then copies ID, sequence, value and flag. The struct remains
`#[repr(C)]` in its original field order. The C wrapper still lends
the array directly. Rust still evaluates `payloads.to_vec()` before
replacing storage. It uses the same deep copy, fresh allocation,
old-owner cleanup and panic handling. Neither getter hint changes.

The [106-byte](results/106/trial.txt) and [119-byte](results/119/trial.txt)
links had the same counts on the second replacement. Each starts
with 16 live rows. These totals include the entire writer through
return. Allocation and String primitives count as calls, following
the [earlier accounting](../extend/method.md#what-the-counts-include).

| Unlabelled replacement | Develop | Label first |
|---|---:|---:|
| Fixed instructions | 63 | 63 |
| Clone instructions per row | 26 | 21 |
| Drop instructions per old row | 6 | 6 |
| Writer instructions | 575 | 495 |
| Stack accesses in writer | 123 | 43 |
| Calls in writer | 3 | 3 |
| Instructions including C entry | 589 | 509 |

On [develop](results/106/develop.txt) ID, sequence and flag each
make a round trip through the stack before reaching the new row.
The trial checks the label at +0xbd through +0xc5, then reads the
scalars at +0x72 through +0x82. Only the bound reload at +0xae
touches the stack in the unlabelled clone. Saving five instructions
and five stack accesses on each of 16 rows accounts for both deltas.
The two bound comparisons remain. There is no iterator helper or
call to the standalone row clone. The previous vector is freed at
+0x1b1 and the new length, capacity and pointer installed at +0x1bc
and +0x1c5.

Text writer instructions fell from 1,023 to 895 and stack accesses
from 203 to 75. Both execute 83 calls. Each text clone calls the
allocation shim, allocates a box and clones a String. Each previous
row frees its buffer and box.

**Code size depends on what is counted.** The writer shrank from
604 to 556 bytes, but a separate 187-byte row clone survives at
[0x8ded0](results/106/trial-clone.txt) and
[0x8df20](results/119/trial-clone.txt). Including the 315-byte C entry,
the three symbols total 1,058 bytes against 919 on develop. The whole
library's `.text` shrank by 240 bytes, from 582,288 to 582,048.
The effect extends beyond the writer. Its address moved from 0x8a730
to 0x8d3f0 at 106 bytes and from 0x8a780 to 0x8d440 at 119 bytes.
Both baseline writers matched the [integrated study](../integrated/README.md)
byte for byte at each length. These ordinary links do not isolate
instruction savings from changes in code placement.

## Ownership and scope

The generated C header and Rust bindings matched their snapshots on
all six builds. The [heap caller](../../heap.c) and [ownership
checks](../../../ownership.c) passed optimized, ASan/UBSan with leak
detection and standalone LeakSanitizer runs against release Rust.
They exercise mixed absent, empty and nonempty labels, repeated use of
the same input, ordered independent snapshots after input release and
replacement, empty clearing and cleanup after storage destruction.

Both callers balanced 0, 1 and 33 allocations and frees on empty,
unlabelled and text writes without reallocation. The fresh vector
requested 640 bytes. Text raised the total to 1,248 bytes on heap and
1,232 on control.

**Keep the shared implementation unchanged.** Clone also serves reads
and JNI. [Untimed C checks](../first/check_clients.py) on both modern
versions passed for both single-read cleanup policies, conditional
reads, vector reads, take and both subscribers. Those checks cannot
establish performance. Both read policies, vector reads, transfers,
the ID-only and weighted subscribers and checked JNI storage still
need evidence before changing shared code. This study makes no JNI
or overall release performance claim.

[Reproduction commands and counting rules](method.md) ·
[Full tables](tables.md) · [Raw attempts and linked code](results) ·
[Original task](https://github.com/milyin/prebindgen/issues/1261)

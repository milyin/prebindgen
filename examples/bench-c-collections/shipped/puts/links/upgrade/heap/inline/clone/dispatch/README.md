# Repeated row transfers and two C batch subscribers

A C application sending ID 42 twice can reuse its scalars after
`storage_put_by_take(s, &p)` on 0.5.1. After
`labelled_storage_put_by_take(s, &p)` the moved row is zeroed.
Refill ID 42, sequence 7, value 3.5, the flag and the optional label
before sending it again. With text, that whole loop took 42.86 ns on
0.5.1, 31.20 ns on pinned develop and 32.80 ns on the inline clone
trial in the first quiet 106-byte series.

**The unlabelled weighted subscriber still looks slower.** It lost
63 of 64 quiet rounds against 0.5.1. Only one of four series cleared
the noise threshold. The [earlier 18% loss](../../../../../../../batches/README.md)
therefore remains unresolved. There is no evidence here that the
inline clone fixes it.

Six comparisons improved over 0.5.1. No loss cleared the rule twice
against either baseline. All twelve comparisons with pinned develop
remain inconclusive. The table shows paired changes in wall time for
the first and second qualifying series. Negative means faster on trial.

| Caller | Label | 106 vs 0.5.1 | 119 vs 0.5.1 | 106 vs develop | 119 vs develop |
|---|---|---:|---:|---:|---:|
| Transfer | Null | −0.81 / −1.85% | −2.96 / −1.86% | +0.45 / +0.54% | −0.36 / −0.44% |
| Transfer | Text | **−23.56 / −24.08%** | **−27.14 / −27.49%** | +4.17 / +4.24% | −2.04 / −2.63% |
| ID sum | Null | **−20.34 / −19.47%** | −4.91 / −6.09% | −0.03 / −0.46% | +0.25 / −1.57% |
| ID sum | Text | **−19.32 / −20.37%** | −6.12 / −4.13% | +0.47 / −2.14% | −0.67 / +0.74% |
| Weighted | Null | +13.97 / +13.46% | +15.66 / +15.86% | −0.59 / −0.47% | −0.09 / +0.07% |
| Weighted | Text | **−11.45 / −9.92%** | **−22.05 / −21.47%** | −0.27 / +1.70% | +0.27 / −0.33% |

Bold pairs cleared both thresholds in both series. Each series needs
at least 14 of 16 agreeing signs and a median magnitude strictly
above its repeat p90. The [full tables](tables.md) show each order,
thread CPU, noise and the [24 decisions](tables.md#both-quiet-series).
Inconclusive results cannot establish parity.

## What the caller pays

The [repeated transfer](../../../../../../../take/take.c) includes
making a new owner for the 14 bytes of `hello, payload` on every
text call. The text loop took **23.56–27.49% less time than 0.5.1**
across the four quiet series. The null loop stayed inside repeat
noise at both source lengths. That comparison includes the complete
refill on both modern builds and the original scalar reuse on 0.5.1.
It cannot isolate the cost of the stores alone.

The text result against pinned develop illustrates why the two
thresholds matter. At 106 bytes the trial took longer in 14 of 16
rounds twice. The median increases of 4.17% and 4.24% were smaller
than repeat p90 of 10.33% and 15.40%. At 119 bytes the signs of both
medians reversed. All transfer comparisons with develop remain
inconclusive.

## Two different subscribers

Both callers migrate from `storage_callback_vec(s, handler)` to
`labelled_storage_callback_vec(s, handler)`. Each dispatch lends 16
rows. The [ID subscriber](../../../../../../../ids/ids.c) sums IDs
0–15 to 120 and ignores the labels. At 106 bytes it improved over
0.5.1 with both label settings. The first null result cleared narrowly
at 20.34% less time against 20.03% repeat p90 with 14 agreeing signs.
At 119 bytes the null changes of −4.91% and −6.09% stayed within
63.34% and 18.53% noise. Both 119-byte comparisons with 0.5.1 and
all ID comparisons with pinned develop remain inconclusive.

The [weighted subscriber](../../../../../../../../storage/callbacks/dispatch.c)
uses IDs 7–22, counts deliveries and adds each row's contribution to
the context as it goes. With no labels the weighted sum is 2,312.
With a 13-byte label on every row it is 4,080. The
[single subtotal](../../../../../../../subtotal/README.md) would
delay observable updates, so this test retains the original loop.

Without text the first quiet 106-byte batch took 19.43 ns on
0.5.1, 22.05 ns on develop and 21.95 ns on trial. Both launch orders
and thread CPU point toward a loss against 0.5.1 throughout. The
first increase of 13.97% missed 14.38% noise. The second increase
of 13.46% cleared 7.89%. At 119 bytes neither increase cleared
17.60% and 18.51% noise respectively.

With text, the weighted subscriber improved over 0.5.1 at both
lengths. The first 106-byte decrease of 11.45% only just exceeded
11.27% noise. The two subscribers have different inputs, loop bodies
and linked positions. Their difference cannot isolate dispatch cost.

## Which code ran

The [106-byte](archive/106/links.json) and [119-byte](archive/119/links.json)
manifests record one ordinary release per side and length shared by
all three clients. The new library hashes differ from the earlier
[single-read study](../inline-c/README.md). Generated bindings match
Git. All six layouts have 40-byte rows aligned to 8 bytes with the
label at byte 32. The two modern builds use identical C executables
across both source lengths.

At both lengths the trial moves both C entries 32 bytes earlier and
both Rust helpers 176 bytes earlier relative to pinned develop.
The [locations](tables.md) differ between lengths too. The normalized
shapes, sizes and resolved call offsets match between modern builds.
The C take and batch entries are 365 and 300 bytes respectively.
The Rust helpers are 273 and 24 bytes. This is a whole-call comparison.
The measurements cannot attribute a change to placement or to the
clone in isolation.

Optimized and ASan/UBSan clients with leak detection passed on every
release. Replacement preserved ID 42 and sequence 7 in storage and
the independent snapshots survived destruction. The batch handlers
borrowed the rows and labels only during dispatch. The checks verified
one delivery per call and one drop of each tracked context. Separate
counts per steady replacement balanced one allocation and free
(40 bytes) without text or three of each (78 bytes) with text.
Neither subscriber allocated or freed during dispatch. The optimized
counter saw no reallocations.

## Evidence

[Build, check and replay](method.md) with the same pins and ordinary
links. The [archive](archive) contains 4,416 timed launches and 276
separate count samples from 23 complete attempts. Twelve qualified
on CPU 3 with sibling CPU 7 averaging 2.26–7.41% busy. Eleven exceeded
the 10% limit. They remain in the tables with every launch intact.

| Source bytes | Caller | Qualifying attempts | Excluded attempts |
|---:|---|---|---|
| 106 | [Transfer](archive/106/take) | 3, 4 | 1, 2 |
| 106 | [ID sum](archive/106/ids) | 1, 9 | 2–8 |
| 106 | [Weighted](archive/106/weighted) | 2, 3 | 1 |
| 119 | [Transfer](archive/119/take) | 1, 2 | None |
| 119 | [ID sum](archive/119/ids) | 1, 2 | [Incomplete run](archive/119/ids-interrupted) before 2 |
| 119 | [Weighted](archive/119/weighted) | 1, 3 | 2 |

The additional incomplete run preserved 12 counts and launch progress
but no timing rows. It contributes to neither the totals above nor
the decisions. All timings stopped after the requested comparisons.

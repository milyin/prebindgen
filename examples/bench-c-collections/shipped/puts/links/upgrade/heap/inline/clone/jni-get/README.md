# Kotlin single reads with the inline label-first clone

Kotlin callers reading an unlabelled row after repeated writes saw the
slowdown again. In the first mixed series, `storageGet(s, onError)`
took 150.89 ns on pinned develop and 152.95 ns with the hint. **With
reads alone the cost remains uncertain.** The first isolated series
went from 155.74 to 159.23 ns, but its paired interval included zero.
Callers still received independent snapshots after replacement and close.

## Single reads

Each cell gives the paired percentage change in series 1 / series 2.
Positive means slower with the hint. A direction requires the whole
interval and both order medians to agree for all four rows of a case
in the [tables](tables.md). Changes use paired rounds, so they can
differ from ratios of the displayed JVM medians.

| Control | Workload | Label | Batches 1–9 | Batches 3–9 | Result |
| --- | --- | --- | ---: | ---: | --- |
| Pinned develop | Mixed | Null | +1.43% / +1.85% | +1.28% / +1.48% | Loss |
| Pinned develop | Mixed | Text | −0.13% / +0.50% | −0.57% / −0.19% | Unresolved |
| Pinned develop | Isolated | Null | +2.21% / +1.23% | +2.79% / +2.64% | Unresolved |
| Pinned develop | Isolated | Text | −0.44% / −0.05% | −1.65% / +0.38% | Unresolved |
| 0.5.1 | Isolated | Null | −1.82% / −2.47% | −1.88% / −1.58% | Unresolved |
| 0.5.1 | Isolated | Text | −9.91% / −9.34% | −9.65% / −9.13% | Gain |

The [mixed caller](results/B-mixed-1/results.csv) reads immediately
after 16,000 replacements and a seed check. The unlabelled loss seen
in the [previous study](../release/README.md) held again in both
series and windows. It was the only one of 12 mixed cases with a
consistent direction. Text take looked slower, but the second full
interval reached −0.11%. The earlier improvement in unlabelled slice
writes also remains uncertain here. Its second late interval reached
+1.04%.

The [isolated caller](Get.kt) seeds two stores once before warmup.
It times only the single read and accumulation of the returned ID.
Against [pinned develop](results/B-get-2/get.csv), both launch orders
pointed to slower unlabelled reads in every window. Both late intervals
supported a loss, but the first full interval ran from −0.57% to
+3.86%. Median same-build differences in that series were 3.20% for
develop and 1.89% for the hint. The data leave room for a read cost
even without repeated writes. All four text intervals crossed zero
in each workload against develop.

For unlabelled reads the hint lost 15 and 13 of 16 mixed rounds over
all nine batches, then 16 and 13 using batches 3–9. In isolation it
lost 10 and 13 rounds over all nine, then 13 and 13 over the last seven.

Against [0.5.1](results/A-get-1/get.csv), isolated text reads improved
in all 32 rounds in both windows. The first series went from 362.47 to
324.08 ns. Without text, both orders favored the hint and both full
intervals were below zero. The first late interval reached +0.03%,
leaving the direction unresolved. Neither isolated case showed a
repeatable loss to 0.5.1. These comparisons use the same hinted
library directly against each control.

## What the measurements cover

The [linked listings](entries.txt) matched the previous study, although
all six library [hashes](sha256.txt) changed with the fresh builds.
The 0.5.1 JNI getter at `0x34250` calls the Rust getter at offset
`+0x128`. Both modern JNI getters start at `0x27a10`, with no separate
row clone. Pinned develop uses 960 bytes and calls String clone at
`+0x9c`. The hint uses 958 bytes and calls it at `+0x7f`. These
static calls do not show which instructions ran for a null label.
The two callers differ in warmup, stores and surrounding work.
Whole-call timings on one host cannot establish why the mixed loss
repeats or rule out an isolated slowdown.

[Reproduction and checks](method.md) cover the three locked releases,
identical modern jars per workload, 40-byte layouts, checked JNI and
the load audit. The [first isolated attempt](results/B-get-1/load.csv)
against develop saw compiler activity in 27 of 29 samples and only
39.79% sibling idle. Both series were excluded together. The other
three attempts qualified. The archive retains all 163 host samples,
520 loads and 20,736 batches, including 18,432 qualifying batches.
No shipping sources or earlier archives changed.

# Kotlin storage writes with the inline row clone

Kotlin callers replacing a row with text saw higher times again, but
neither earlier text loss passed the full repeat rule on fresh builds.
In the first mixed series, `storagePutByTake(s, seed, onError)` went
from 152.89 ns on pinned develop to 155.73 ns with the hint. The second
series left the direction uncertain. Callers kept independent snapshots
after replacing the rows and closing storage.

**Single reads without text slowed against pinned develop.** In the first
series, `storageGet(s, onError)` took 150.53 ns on develop and 152.55 ns
with the hint. The loss held across both series, launch orders and
batch windows. Against 0.5.1 all 18 cases improved. No shipping code changed.

## Fresh comparison with pinned develop

The [tables](tables.md) report paired changes in series 1 / series 2.
Positive means slower with the hint. Percentages use round scores and
can differ from ratios of the displayed JVM medians. Each direction
requires both order medians and the entire interval to agree in all
four rows for that case.

| Operation and label | Batches 1–9 | Batches 3–9 | Result |
| --- | ---: | ---: | --- |
| Mixed take, text | +2.24% / +1.41% | +2.09% / +1.80% | Unresolved |
| Separate take, text | +2.04% / +0.82% | +1.60% / +1.07% | Unresolved |
| Borrowed write, text | +1.30% / +1.08% | +1.31% / +1.36% | Unresolved |
| Mixed single get, null | +1.48% / +1.11% | +1.48% / +1.14% | Loss |
| Mixed slice write, null | −3.20% / −2.99% | −3.06% / −2.94% | Gain |
| Borrowed write, null | −2.45% / −2.15% | −2.13% / −2.03% | Gain |

The [earlier hint comparison](../hint/README.md) found losses for mixed
take and borrowed writes with text. All order medians still point to
slower calls for both. In the [mixed run](results/B-mixed-1/results.csv),
text take lost 14 and 11 of 16 rounds over all nine batches. The second
interval spanned −1.23% to +3.96% and still crossed zero after dropping
the first two batches. In the [write control](results/B-writes-1/writes.csv),
`read-text` means the borrowed write `storagePutByRead(storage, p, handler)`.
It lost 13 and 12 rounds. The second full interval spanned −0.22% to
+1.90%. Both late intervals supported a loss. Separate take calls
`storagePutByTake` in the same control and all four intervals crossed zero.

In the earlier study, the unlabelled single read was uncertain in
the late window. Here it lost 16 and 14 rounds over nine batches,
16 and 13 over the last seven. Only the two unlabelled writes above
improved. The other 13 of 16 cases remain unresolved, including both
vector reads and all callbacks. Uncertainty leaves room for a loss.

## Direct comparison with 0.5.1

**All 18 cases improved against 0.5.1.** The same hinted library faced
0.5.1 directly in [mixed calls](results/A-mixed-3/results.csv),
[separate writes](results/A-writes-1/writes.csv) and
[isolated slices](results/A-slice-1/slice.csv). The first mixed series
took 376.56 ns for text take on 0.5.1 and 158.12 ns with the hint.
The percentages below come only from the qualifying release pairs.

| Operation and label | Batches 1–9 | Batches 3–9 |
| --- | ---: | ---: |
| Mixed take, text | −57.76% / −58.20% | −57.78% / −58.22% |
| Separate take, text | −57.54% / −58.28% | −57.32% / −58.24% |
| Borrowed write, text | −53.39% / −53.72% | −53.38% / −53.76% |
| Mixed single get, null | −11.29% / −11.93% | −11.39% / −11.78% |
| Mixed slice write, null | −18.20% / −16.88% | −17.98% / −16.94% |
| Mixed slice write, text | −46.11% / −46.34% | −46.05% / −46.59% |
| Isolated slice write, null | −5.20% / −4.67% | −5.09% / −4.97% |
| Isolated slice write, text | −25.24% / −25.19% | −25.37% / −24.88% |

## What changed in the linked code

Both modern [listings](entries.txt) matched the [prior study](../hint/entries.txt)
including locations and selected calls, although the full library hashes
differed. In JNI the entry points for take and borrowed writes stayed
at `0x29810` and `0x29510`. Take calls the Rust writer at entry +0x15f.
Its normalized 273 bytes moved from `0x516c0` to `0x51630`. The borrowed
entry calls its writer at +0x187. That writer moved from `0x514f0` to
`0x51480`, shrank from 452 to 420 bytes and called String clone at
+0x69 instead of +0x85. The hint retained the 556-byte slice writer
in JNI and C. Neither modern library needed a separate row clone.
Whole-call timings on this host cannot isolate the effect of code
placement or of copying the label first.

## Checks and attempts

The [commands](method.md) reproduce the [pinned builds](pins),
binding comparisons, [40-byte rows](layout.csv), [shared modern jars](sha256.txt)
and [checked JNI results](checks.txt). All checks passed. Both modern
builds used the same storage smoke jar.

Five of seven [attempts](tables.md#host-activity) on 29 December 2026
qualified. The first mixed comparison with 0.5.1 had compiler activity
in 87 of 117 samples and only 62.65% sibling idle. The second had
15 of 97 samples with compiler activity. The third qualified with
96.70% sibling idle and no sampled interference. All attempts remain
in the archive, including 460 host samples and 910 verified library
loads (14 checked preflights and 896 timing JVMs). Of 66,816 batches,
39,168 contributed to the conclusions. Even a qualifying attempt can
contain noise. The hinted separate take without text had a 54.01%
same-build difference in the second late window. We kept both launches.

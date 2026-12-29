# Kotlin storage with a label-first row clone

Kotlin callers writing 16 unlabelled rows saw a small speedup, but
reading them back took longer. In the first mixed series against
pinned develop, `storagePutSlice(s, rows, onError)` went from 305.64
to 302.22 ns. `storageGetVec(s, onError)` went from 558.74 to
610.36 ns. Both builds kept the original 16 rows after the caller
cleared its list. **Three read regressions repeated against develop.**

## Compared with unchanged develop

Paired changes show series 1 / series 2. Positive means slower with
the trial. Each direction below held in both launch orders and both
windows in the [full tables](tables.md).

| Case | Batches 1–9 | Batches 3–9 |
| --- | ---: | ---: |
| Mixed single get, null | +1.62% / +1.95% | +1.53% / +1.85% |
| Mixed vector get, null | +9.30% / +9.57% | +9.09% / +9.08% |
| Mixed vector get, text | +0.89% / +0.89% | +0.77% / +1.24% |
| Mixed slice write, null | −1.43% / −0.86% | −1.73% / −1.36% |
| Isolated slice write, null | −2.08% / −2.03% | −1.40% / −2.44% |

All other comparisons against develop were unresolved in both
windows. These include text slice writes, text single reads, take,
item and batch delivery and the separate borrowed write control.
For example, the first late `storagePutByRead` interval without text
was just below zero, but the launch orders disagreed and the second
interval crossed zero. Small changes remain possible.

## Compared directly with 0.5.1

Isolated slice replacement improved with either label in both windows.
Over all nine batches it gained 3.12% / 3.79% without labels and
25.41% / 25.33% with text. Borrowed writes gained 23.16% / 22.46%
without labels and 53.46% / 53.43% with text. The take control also
gained in both windows. The [earlier write comparison](https://github.com/milyin/prebindgen/issues/1042#issuecomment-8150533850)
used a different modern revision. No samples from that comparison or
the [writer hint study](../../jni/README.md) enter these results.

All twelve mixed cases also gained in both windows. Even the three
reads that regressed against develop were faster than 0.5.1. Across
nine batches, the trial gained 10.20% / 10.52% on unlabelled single
reads, 79.53% / 79.59% on unlabelled vector reads and 65.45% / 65.68%
on text vector reads.

All six attempts qualified on 29 December 2026. We kept 768 timed
JVMs and 41,472 batch totals with no exclusions. None of the 277 host
samples showed a competing build or second JVM. Sibling idle ranged
from 93.12% to 98.86%.

## What changed in the linked code

The [disposable tree](../build_clone.py) changes only the Clone
implementation. It keeps both getter hints and the ordinary slice copy.
The [linked calls](entries.txt) show how the public operations differ.

* The trial's single-row JNI getter shrank from 960 to 896 bytes.
  With a present row it calls the 187-byte row clone at +0x4d.
* Both vector JNI entries call Vec.clone at +0x4b. The helper shrank
  from 499 to 279 bytes. The trial calls the same row clone at +0x8e
  inside the loop, copies the result from the stack and advances by
  40 bytes. Both call sites use slot 0x90e60 targeting 0x51bd0.
* The slice writer shrank from 604 to 556 bytes and the borrowed
  writer from 452 to 420. Both still contain the row copy and can
  call String.clone directly. Neither calls the separate row clone.
  The consuming writer stays at 273 bytes.

All 38 modern JNI exports moved and one changed size. The observed
calls are consistent with extra work per retrieved row, but these
whole-call measurements on one host do not establish the cost of
individual instructions or rule out placement effects. The gains
on writes alone cannot justify adopting the change. The shared
source, generator and runtime remain unchanged.

See the [method and replay commands](method.md), [pins](pins),
[hashes](sha256.txt), [layout](layout.csv) and [tables with raw
batches and host samples](tables.md).

# Kotlin calls to the shared slice writer

Kotlin callers can still use `storagePutSlice(s, rows, onError)`.
On the first isolated run with 16 unlabelled rows the per-call
medians were 357.71 ns on develop and 353.45 ns with the hint.
The paired interval crossed zero. **Neither isolated label case
showed a repeatable change from develop** in either window.

Against develop, the mixed unlabelled write changed by −1.34%
and +0.02% across all nine batches. The text write changed by
−0.10% and +0.37%. Neither cleared in either window. No mixed
case showed a repeatable loss. Text batch delivery gained in both
windows and the text single-row read gained only over all nine
batches. Neither calls this writer in its timed loop.

Against 0.5.1, all twelve mixed cases gained in both windows.
Slice writes gained 9.32% and 9.14% without labels, 47.07% and
47.11% with text over all nine batches. In isolation text writes
gained about 26% in both windows. The isolated null result is
sensitive to the window. It gained 3.41% and 3.40% with all nine
batches. The second late interval crossed zero. **Small changes
from develop remain possible.**

## What ran

[Builds A, B and D](pins) are 0.5.1, unchanged develop and the
[one-line experiment](../README.md). Each started from a clean Git
archive at the same name. The [hashes](sha256.txt) include the
locks, caller jars, libraries and two modern Rust inputs. The
[isolated study](../../../../../../../../bench-jni-storage/slice/isolated/README.md)
supplied the caller. The two ABI-specific jars reproduced its A
and D hashes. B and D used the same jar in every comparison.

[Linked symbols](entries.txt) show **a separate 604-byte writer in
all three libraries**. At +0x68b the 3,017-byte develop JNI entry
calls indirectly. The hinted 3,016-byte entry calls directly. The
writer moved from 0x35ed0 to 0x2c4d0, retaining its normalized
instruction shape. All 33 JNI exports moved, one resized. As with
the [getter hints](../../../../../../../../bench-jni-storage/getters/isolation/hints/README.md),
these timings measure the whole public call. They cannot isolate
a cost per instruction or prove equivalence.

The generated Rust and Kotlin matched Git. The [row layout](layout.csv)
matched across all three builds. All passed checked JNI recovery
and snapshot tests, including distinct returned rows, mixed labels,
ordered readback after replacement and release, and empty clearing.
The candidate passed the shipped storage smoke test, including
retained deliveries, expected callback failures and recovery.
Each comparison also ran the caller's checked preflight. Timing
used unchecked JNI in separate JVMs.

## Reading the tables

[Tables and raw batches](tables.md) compare D with B and A
separately. The raw CSVs use A and B to mean the left and right
side of that comparison. For example, in `B-slice.csv`, A is
unchanged develop and B is the hint. The [fixed protocol](../../../../../../../../bench-jni-storage/README.md#protocol-fixed-before-timing)
uses two series of 16 balanced ABBA or BAAB rounds. Each fresh JVM
warms up for ten passes then measures nine, alternating label order.
The isolated caller times only 16-row slice replacement. The mixed
caller includes take, single and vector reads, item and batch
callbacks and replacement. Both verify stored values outside timing.

Each launch contributes the median time per call over batches 1–9
or 3–9. The paired change uses the median of 16 round scores, each
the mean of the two log ratios, converted to percent. Both order
medians and ranks 4 through 13 must agree in sign in both series.
Repeat columns show median and maximum absolute percentage change
within one build and round. Interpret each window separately.

The [host samples](tables.md#host-activity) cover all five
comparisons, 640 timed JVMs. No sample showed a compiler or second
JVM. The first mixed attempt against develop had only 67.32% idle
on CPU 0. We retained that [complete attempt](B-mixed-1.csv) and
repeated it after seeing the host activity and results, applying
the 80% preflight level to sibling idle over the run as well.
The repeat reached 90.52%. Neither attempt found a repeatable loss.
The isolated release comparison was close to this cutoff (80.07%).
These checks can miss short bursts and some same-build repeats
varied by more than 100%.

## Reproduce

Run from the repository root. The first command after setting the
directory replays the archived comparisons. The remaining steps
use a fresh absolute scratch name in `out` and the populated Cargo
cache from the [C setup](../README.md#reproduce). Make both Git
pins available. We used upstream Rust/Cargo 1.93.1, release builds
with `--locked --offline`, Kotlin/JVM 2.1.0 and Temurin 17.0.21.1+2.

```sh
set -eo pipefail
here=examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/jni
bash "$here/tables.sh" | diff -u "$here/tables.md" -
export CARGO_BUILD_JOBS=6
LC_ALL=C bash "$here/prepare.sh" "$out"
bash "$here/entries.sh" "$out"
bash "$here/compare.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
```

[Preparation](prepare.sh) uses the JNI A lock and the adjusted
develop lock for B and D. The [runner](compare.sh) waits for at
least 80% idle over 15 seconds overall and on CPUs 4 and 0.
[Measurement](../../../../../../../../bench-jni-storage/measure.py)
pins the JVM to CPU 4 with G1, 256 MiB fixed heap, two active
processors and `-Xbatch`. CPU 2 samples activity every two seconds.
After a run, each comparison directory contains `slice.csv` or
`results.csv` and `slice-load.csv` or `mixed-load.csv`. For replay
in a scratch checkout, copy these to this directory as
`NAME.csv` and `NAME-load.csv` using the comparison directory name.
To repeat a comparison, move its complete directory aside with a
numeric suffix (for example `B-mixed-1`), then rerun `compare.sh`.
It skips existing directories. The table script includes numbered
attempts separately.

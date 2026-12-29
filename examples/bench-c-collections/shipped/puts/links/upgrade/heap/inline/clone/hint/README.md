# Inlining the label-first row clone in Kotlin storage

Copying the label first made Kotlin snapshots slower in the earlier
trial. In the first direct mixed series, reading 16 unlabelled rows with
`storageGetVec(s, onError)` went from 607.51 ns with that trial to
536.71 ns with the inline hint. Clearing the caller's list, replacing
storage and closing it still left the snapshots intact.

**The hint improved unlabelled reads over the first trial.** Against the
original develop base, read performance remains unresolved and two
writes with text labels slowed down. Both trials kept the 556-byte slice writer.

## Compared directly with the first trial

The [new measurements](tables.md) pair the hint separately with each
control. All changes below are series 1 / series 2, with negative values
meaning faster calls. The percentages use paired rounds, so they can
differ from ratios of the displayed JVM medians.

| Case | Batches 1–9 | Batches 3–9 | Verdict |
| --- | ---: | ---: | --- |
| Mixed single get, null | −1.37% / −2.01% | −1.63% / −2.12% | Gain |
| Mixed vector get, null | −11.20% / −11.52% | −11.12% / −11.17% | Gain |
| Mixed vector get, text | −1.59% / −1.90% | −1.81% / −2.02% | Unresolved |

Text vectors improved over all nine batches, but the second late
interval reached +0.20%. Mixed unlabelled slice writes also gained only
over all nine batches. All 16 cases outside the two gains remain
unresolved. No loss repeated against the first trial. In particular,
the text writes below do not show a clear loss against this control.

## Compared directly with pinned develop

The [earlier study](../jni/README.md) found three read losses. **None
repeated across both windows with the hint.** Both vector estimates
favoured the hint, but some intervals crossed zero. For single reads
without text the loss repeated over all nine batches. The second late
interval ran from −0.12% to +1.88%, leaving that loss open. These data
cannot establish equal performance.

Paired changes show series 1 / series 2. Positive means slower with the
hint. Each verdict requires agreement in both launch orders, both series
and both windows in the [full tables](tables.md).

| Case | Batches 1–9 | Batches 3–9 | Verdict |
| --- | ---: | ---: | --- |
| Mixed single get, null | +1.08% / +1.52% | +0.94% / +1.10% | Unresolved |
| Mixed vector get, null | −2.32% / −1.97% | −2.23% / −1.75% | Unresolved |
| Mixed vector get, text | −0.65% / −0.22% | −0.80% / −0.59% | Unresolved |
| Mixed take, text | +2.53% / +1.64% | +2.51% / +2.02% | Loss |
| Borrowed write, text | +1.46% / +1.32% | +1.48% / +1.36% | Loss |
| Borrowed write, null | −2.05% / −2.14% | −2.19% / −2.25% | Gain |
| Mixed slice write, null | −2.86% / −4.04% | −2.89% / −3.79% | Gain |

The two text write losses are new relative to the earlier study's
verdicts. The separate take control with text also lost over all nine
batches, but its first late interval crossed zero. Isolated unlabelled
slices gained in the late window only. All 14 cases outside the two gains
and two losses remain unresolved, including every callback case.

## What ran

[Only the explicit Clone method](trees.py) gained `#[inline]`.
The [linked code](entries.txt) shows the separate 187-byte row clone
in the first trial. The JNI getter calls it at +0x4d, the vector loop
at +0x8e and the C getter at +0x1c. All three calls and the symbol
disappear with the hint. The JNI and C slice entries still call the
556-byte writer, whose normalized instruction hash stays
`bebb93ecd767` across both trials and both libraries.

| Symbol size in bytes | Pinned develop | First trial | Hint |
| --- | ---: | ---: | ---: |
| JNI single getter | 960 | 896 | 958 |
| JNI vector getter | 3,334 | 3,334 | 3,334 |
| Vector clone helper | 499 | 279 | 440 |
| C single getter | 510 | 416 | 499 |
| Rust slice writer | 604 | 556 | 556 |
| Rust borrowed writer | 452 | 420 | 420 |

The listed JNI entry addresses match between pinned develop and the
hint. They move relative to the first trial. Even the JNI take entry
and Rust take writer have matching normalized instructions in all three
builds. Whole-call measurements on one host cannot isolate the cost of
the clone call or explain the text write losses.

No shipping code changed. The new losses and unresolved reads leave
adoption open. Matched C comparisons at both source lengths and a
direct comparison with 0.5.1 are still needed. The earlier release
comparison measured a different candidate.

## Checks and samples

The [build and replay commands](method.md) cover three clean locked
releases, matching generated files, [row layouts](layout.csv), shared
[jars and hashes](sha256.txt), checked JNI recovery, reuse and snapshots.
All checks passed. The [six attempts](tables.md#host-activity) on
29 December 2026 qualified without exclusions. Across 277 samples
there was no sampled compiler or second JVM. Sibling idle ranged from
91.45% to 97.37%. All 780 loads matched, including 12 checked preflights.
The 768 timing JVMs supplied 41,472 batch totals.

The host rule still allows short disturbances. In the isolated slice
comparison against the first trial, the largest same-build difference
between hinted launches for unlabelled writes was 100.94% in series
two. We kept both launches and every other sample.

# Retained item callbacks after Kotlin naming changes

**The guard improved null and text callbacks against develop.** Against
0.5.1, text and batch delivery improved. Null items were inconclusive
in the three-way comparison below. A [separate repeat](#additional-comparison-against-051)
found gains of 14.28% and 16.97% for null items. The [first host](../README.md)
and [reviewer’s repeat](https://github.com/milyin/prebindgen/pull/1121#issuecomment-7901672771)
also showed gains for both labels.

| Item | Comparison | Series 1 change % [interval] | Series 2 change % [interval] |
| --- | --- | ---: | ---: |
| Null | Develop vs 0.5.1 | +0.68 [−4.44, +13.96] | −1.10 [−3.05, −0.01] |
| Text | Develop vs 0.5.1 | −9.67 [−14.80, +0.44] | −12.98 [−15.31, −9.69] |
| Null | Guard vs 0.5.1 | −20.84 [−31.87, −11.20] | −8.32 [−26.87, +8.30] |
| Text | Guard vs 0.5.1 | −19.21 [−29.33, −16.81] | −14.13 [−27.65, −10.20] |
| Null | Guard vs develop | −21.47 [−26.06, −15.16] | −16.33 [−16.69, −15.50] |
| Text | Guard vs develop | −15.56 [−18.25, −3.79] | −4.60 [−9.19, −3.12] |

The historical slowdown on unchanged develop did not reproduce reliably.
The first series had opposite signs by launch order. For the guard against
0.5.1, both orders favored the guard in both series, but the median absolute
same-build change for null items reached 24.92% on the guard. Keeping only
batches 3–9 still left the null result open. The [row-count probe](../README.md#where-the-savings-occur)
on the first host linked the saving to work per callback. The naming merge
left the generated storage bindings unchanged.

## Controls

Against 0.5.1 the guarded build kept both batch gains (79–85%), both
vector gains (66–82%) and the gain on single reads with text (12–20%).
Both [slice writes](https://github.com/milyin/prebindgen/issues/1117) still
lost. Both [takes](https://github.com/milyin/prebindgen/issues/1119) and the
single get without text were unresolved. This branch measures the callback
change alone.

Against unchanged develop, both item cases improved. All ten controls
were unresolved. In particular, single get with text changed by −8.24%
and −0.01%, leaving the [earlier slowdown](../README.md#text-get-control)
unconfirmed on this host. Null vector get was also unresolved. Text take
cost 3.06% more in the second series, but the first series had mixed
launch orders. All three comparisons kept their classifications when
restricted to batches 3–9.

## Additional comparison against 0.5.1

Because the three-way comparison was noisy, I repeated the baseline
comparison alone with the same binaries and all 12 cases. I started it
after a ten-second window with more than 65% idle time across the host,
on CPU 4 and on its sibling. No other JVM or compiler appeared in the
two-second process samples during this comparison. The first series
still showed large variation. Median repeat noise for null callbacks
on the guard was 27.06% in series one and 2.11% in series two.

| Item | Series | 0.5.1 ns | Guard ns | Change % [interval] |
| --- | ---: | ---: | ---: | ---: |
| Null | 1 | 240.17 | 188.16 | −14.28 [−35.50, −8.07] |
| Null | 2 | 199.26 | 162.66 | −16.97 [−24.51, −15.58] |
| Text | 1 | 490.32 | 401.69 | −15.07 [−33.89, −4.74] |
| Text | 2 | 409.49 | 322.22 | −20.27 [−22.08, −17.60] |

Both item cases improved in both launch orders and both series. Batch
delivery kept its 80–85% gain. The two slice losses remained. Null take
improved here but became unresolved with batches 3–9 alone. All other
classifications held in that check. These are separate observations on a
shared host. The extra comparison cannot resolve the earlier interval
or establish a portable speedup.

## Run conditions

The first three [tables](#paired-results) cover one complete set of
comparisons. The last table covers the separate baseline repeat.
All timings followed the builds and tests. The host was shared.
A process check every two seconds found no concurrent Rust
builds during this set. It saw another Java process in one sample during
the guard comparison with 0.5.1 and three during the comparison with
develop. CPU affinity does not reserve a core or prevent contention
on its sibling.

An earlier attempt overlapped a build and stopped partway through its
third comparison. No samples from that partial comparison
enter these results. The two complete earlier comparisons are available
separately for audit using [summarize.py](../../summarize.py).
[Develop vs 0.5.1](first-develop.csv) left null delivery unresolved.
[Guard vs 0.5.1](first-guarded.csv) found a null gain (−19.94% and
−10.84%) but left text unresolved. The change in classifications between
attempts underscores the noise. No rounds were pooled across attempts.

## Reproduction

The Kotlin naming changes from [PR 1116](https://github.com/milyin/prebindgen/pull/1116)
merged cleanly into [the reviewed branch](https://github.com/milyin/prebindgen/commit/373dbcae0545c7ae40908fb7545fe385f7c0ccb9).
This repeat uses clean archives, shipped handlers and the same [caller](../../Bench.kt).
The new host ran Linux 7.0.0-56 on an Intel Core i7-7700K with Rust and Cargo
1.93.0, Kotlin 2.1.0, Temurin 17.0.21.1+2 and Python 3.14.9. The two JAR
hashes match [the earlier run](../README.md#reproduction). Native hashes
differ, so comparisons here only pair artifacts built together on this host.

| Build | Revision | SHA-256 of libperftest_kotlin.so |
| --- | --- | --- |
| A · 0.5.1 | [5e149f869710dfb71162c5af854c20e3ccb44cef](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef) | `639d4d31e7095bef071c907b3876b4abd923535fd296995d3d29db390723404d` |
| B · develop | [2ca5efcc26d68cf9845ca841ae59241cfa834500](https://github.com/milyin/prebindgen/commit/2ca5efcc26d68cf9845ca841ae59241cfa834500) | `aa1710b73be42a7d02853a0088aaa985e0e4d934ae3acae53424346880b0efd0` |
| D · guarded string | [4dc7f0345027c2e6488b215844df2dbe8bc80cb9](https://github.com/milyin/prebindgen/commit/4dc7f0345027c2e6488b215844df2dbe8bc80cb9) | `f3787c1621e09c95c83e723c168b6f2088a57689d93a0f4f02029958e1ccecfc` |

The SHA-256 of `bench.jar` was
`fa102f4eead3441359064cb0eecc752bcb8292ef199cfa6671482afd830b4ebe` for A
and `382bd81c5e5f8b3404bbf2a64879d5f36cc69081e913eeb5410bcc291147f1cc`
for both B and D. The two release builds of the newer bindings matched
their Rust and Kotlin snapshots. The Kotlin sources were identical between
them. The [single-get wrapper comparison](../README.md#text-get-control)
again matched all 200 normalized instructions.

From the repository root with cached dependencies, run in Bash on an idle host.

```bash
set -euo pipefail
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
unset CARGO_TARGET_DIR
bench=$(realpath examples/bench-jni-storage)
mkdir -p target
out=$(mktemp -d "$PWD/target/item-repeat.XXXXXXXX")
build() {
    mkdir "$out/$1"
    git archive "$2" | tar -C "$out/$1" -xf -
    cp "$bench/$3.lock.snapshot" "$out/$1/Cargo.lock"
    (cd "$out/$1" && cargo build --locked --offline --release -p perftest-kotlin)
}
build A 5e149f869710dfb71162c5af854c20e3ccb44cef A
build B 2ca5efcc26d68cf9845ca841ae59241cfa834500 B
build D 4dc7f0345027c2e6488b215844df2dbe8bc80cb9 B
cd "$out"
for pair in AB AD BD; do
    mkdir "$pair"
    ln -s "../${pair:0:1}" "$pair/A"
    ln -s "../${pair:1:1}" "$pair/B"
done
bash "$bench/compile.sh" AB
sha256sum A/bench.jar >baseline.sha
bash "$bench/compile.sh" AD
sha256sum --check baseline.sha
cmp B/bench.jar D/bench.jar
for pair in AB AD BD; do
    python3 "$bench/measure.py" "$pair"
    python3 "$bench/summarize.py" "$pair/results.csv"
    python3 "$bench/summarize.py" --late "$pair/results.csv"
done
```

To repeat the last comparison alone, recreate the two symlinks for AD
under a fresh directory, pointing at the same A and D builds. Run the
last three Python commands with `pair` set to that directory.

## Boundary checks

The [workspace checks](../README.md#reproduction) passed with the saved
`B.lock.snapshot` copied to `Cargo.lock`, including formatting, Clippy,
836 tests, 519 generated files, sanitized C, the separate header test
and checked JNI. All 61 plain and bulk JNI snapshots matched.
Four checked JVMs passed 130 cases each. To repeat the smoke check separately
from timing, run from the repository root with fresh output directories.

```bash
python3 examples/bench-bulk/run.py --output target/item-bulk --fetch --check-generated --build-only
python3 examples/bench-bulk/run.py --prepared target/item-bulk --output target/item-smoke \
    --check-jni --jvms 2 --warmup 1 --batches 1 --target-ms 2
```

The [storage tests](../../../perftest-kotlin/kotlin/io/prebindgen/perftest/labelled/StorageSmoke.kt)
verified zero calls on empty storage, 20,000 ordered mixed rows and reuse
after throws on both absent and present text. Both owners closed. Concurrent
close and isolated workers passed without local-reference warnings. In five
additional [trials](Race.kt) in one checked JVM, a latch held the first
callback until two closing threads were blocked on the two
owners. Releasing it delivered all 2,048 alternating null and Unicode rows
in order and allowed both closes to finish.

After the release comparisons, from the output directory run

```bash
kotlinc -cp B/bench.jar "$bench/item/repeat/Race.kt" -d race.jar
java -Xcheck:jni -Djava.library.path=D/target/release -cp B/bench.jar:race.jar RaceKt
```

## Paired results

Each [fixed comparison](../../README.md#protocol-fixed-before-timing) began
with a separate checked JNI launch per build. The two series of 16 balanced
rounds each used 64 fresh JVMs pinned to CPU 4. Registration, seeding and
close stayed outside timing. No samples were removed. The A and B columns
below give the reference and candidate for that table in ns per complete
call. Changes are median paired round percentages with sign intervals
(ranks 4 and 13). AB and BA split by launch order. Repeat columns show the
median (maximum) absolute same-build change in percent. A direction requires
agreement of both intervals and all four order medians. These intervals
apply per case and assume independent rounds. An unresolved comparison
cannot establish equivalence.

### 0.5.1 and unchanged develop

[Raw samples](develop.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 35.96 | 31.74 | -13.30 [-14.73, +11.99] | -13.95 | -11.88 | 1.40 (33.31) | 5.73 (77.46) | unresolved |
| take-null | 2 | 35.85 | 30.61 | -14.72 [-16.24, -14.16] | -15.25 | -14.82 | 1.15 (24.14) | 0.94 (6.89) | unresolved |
| take-text | 1 | 392.25 | 392.14 | -1.25 [-12.00, +19.95] | -5.61 | +2.63 | 13.88 (85.17) | 20.02 (76.22) | unresolved |
| take-text | 2 | 372.63 | 363.36 | -3.23 [-4.89, -1.67] | -3.47 | -3.10 | 4.09 (87.43) | 4.43 (32.39) | unresolved |
| get-null | 1 | 179.73 | 170.07 | -4.47 [-18.87, +14.96] | -7.82 | -8.86 | 10.00 (45.14) | 8.32 (81.08) | unresolved |
| get-null | 2 | 174.80 | 160.45 | -8.70 [-9.92, -7.03] | -8.01 | -8.21 | 2.19 (87.91) | 1.02 (9.06) | unresolved |
| get-text | 1 | 410.13 | 355.16 | -12.32 [-16.75, -6.48] | -17.32 | -3.60 | 6.81 (42.15) | 12.28 (42.25) | gain |
| get-text | 2 | 395.94 | 326.32 | -16.44 [-19.19, -12.63] | -17.52 | -16.57 | 2.24 (12.96) | 3.55 (33.39) | gain |
| item-null | 1 | 201.13 | 203.83 | +0.68 [-4.44, +13.96] | -0.84 | +3.19 | 4.88 (41.31) | 14.51 (80.98) | unresolved |
| item-null | 2 | 197.60 | 194.30 | -1.10 [-3.05, -0.01] | -1.17 | -1.22 | 1.66 (24.26) | 0.79 (15.08) | unresolved |
| item-text | 1 | 416.43 | 385.88 | -9.67 [-14.80, +0.44] | -14.37 | -3.76 | 12.46 (71.06) | 16.08 (34.71) | unresolved |
| item-text | 2 | 396.80 | 339.78 | -12.98 [-15.31, -9.69] | -14.00 | -14.53 | 4.30 (75.85) | 2.91 (52.31) | unresolved |
| slice-null | 1 | 342.80 | 13969.67 | +3917.56 [+3658.63, +4771.53] | +3769.05 | +3983.95 | 1.86 (48.42) | 13.88 (81.13) | loss |
| slice-null | 2 | 342.97 | 12965.48 | +3691.50 [+3578.11, +3722.06] | +3666.02 | +3690.38 | 2.91 (40.40) | 1.75 (35.11) | loss |
| slice-text | 1 | 8682.69 | 26019.21 | +194.37 [+174.87, +219.30] | +186.80 | +214.96 | 11.68 (27.60) | 14.09 (56.74) | loss |
| slice-text | 2 | 7852.27 | 22755.56 | +190.72 [+186.04, +198.79] | +188.22 | +190.87 | 2.75 (47.04) | 2.05 (38.96) | loss |
| vector-null | 1 | 3095.86 | 589.48 | -80.88 [-83.16, -80.15] | -81.02 | -80.43 | 5.11 (50.42) | 6.36 (80.73) | gain |
| vector-null | 2 | 2956.48 | 571.48 | -80.75 [-81.09, -80.46] | -80.70 | -80.69 | 1.46 (78.31) | 1.47 (5.66) | gain |
| vector-text | 1 | 7573.45 | 2520.16 | -65.61 [-67.71, -61.25] | -66.98 | -64.74 | 9.20 (55.13) | 14.05 (91.94) | gain |
| vector-text | 2 | 7098.62 | 2357.93 | -66.80 [-67.97, -66.00] | -66.84 | -66.72 | 3.38 (65.92) | 0.95 (3.17) | gain |
| batch-null | 1 | 4711.38 | 706.86 | -84.57 [-86.44, -82.79] | -85.29 | -84.94 | 4.25 (53.72) | 7.87 (91.66) | gain |
| batch-null | 2 | 4458.93 | 690.93 | -84.57 [-84.95, -84.38] | -84.59 | -84.47 | 1.15 (94.64) | 1.61 (5.83) | gain |
| batch-text | 1 | 8411.17 | 1640.21 | -79.10 [-82.17, -77.41] | -80.80 | -78.69 | 8.26 (52.53) | 11.02 (93.98) | gain |
| batch-text | 2 | 7885.27 | 1582.31 | -79.76 [-80.24, -79.58] | -80.05 | -79.83 | 5.12 (75.76) | 1.56 (14.92) | gain |

### 0.5.1 and the guard

[Raw samples](guarded.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 47.78 | 51.07 | -5.60 [-14.16, +6.16] | -4.18 | -5.03 | 19.19 (51.72) | 3.04 (43.94) | unresolved |
| take-null | 2 | 40.45 | 41.82 | -5.50 [-14.17, +12.51] | -5.74 | -6.34 | 7.26 (45.44) | 5.85 (57.09) | unresolved |
| take-text | 1 | 617.69 | 546.23 | -8.05 [-20.65, +8.77] | -3.58 | -2.93 | 21.59 (69.13) | 9.62 (40.35) | unresolved |
| take-text | 2 | 510.83 | 543.58 | +2.02 [-15.51, +27.66] | +5.58 | +0.02 | 14.31 (73.29) | 23.31 (47.06) | unresolved |
| get-null | 1 | 288.39 | 267.58 | -9.72 [-16.87, +13.75] | -7.74 | -4.93 | 16.96 (70.25) | 10.99 (46.28) | unresolved |
| get-null | 2 | 247.39 | 225.07 | -10.25 [-17.43, +18.51] | -5.10 | -6.96 | 27.16 (50.61) | 25.89 (85.38) | unresolved |
| get-text | 1 | 555.69 | 454.93 | -19.77 [-24.33, -10.19] | -19.85 | -18.51 | 23.54 (58.22) | 9.89 (43.67) | gain |
| get-text | 2 | 574.12 | 451.98 | -11.65 [-25.02, -1.91] | -14.60 | -14.22 | 17.12 (52.63) | 17.67 (53.95) | gain |
| item-null | 1 | 304.54 | 240.15 | -20.84 [-31.87, -11.20] | -19.11 | -16.15 | 19.33 (57.79) | 10.08 (43.84) | unresolved |
| item-null | 2 | 235.81 | 219.51 | -8.32 [-26.87, +8.30] | -4.29 | -19.09 | 16.36 (85.58) | 24.92 (83.14) | unresolved |
| item-text | 1 | 636.85 | 434.91 | -19.21 [-29.33, -16.81] | -23.28 | -18.12 | 8.58 (53.32) | 13.93 (47.47) | gain |
| item-text | 2 | 529.25 | 449.77 | -14.13 [-27.65, -10.20] | -15.55 | -13.35 | 21.85 (54.34) | 11.67 (76.38) | gain |
| slice-null | 1 | 464.81 | 18477.93 | +3753.17 [+3518.11, +4566.22] | +4039.50 | +3811.17 | 9.13 (59.75) | 9.11 (43.37) | loss |
| slice-null | 2 | 382.10 | 17565.26 | +3953.57 [+3437.70, +4616.47] | +4252.27 | +3860.24 | 11.30 (64.05) | 20.60 (72.70) | loss |
| slice-text | 1 | 11709.77 | 31750.76 | +190.26 [+161.91, +219.41] | +180.62 | +202.52 | 13.14 (44.82) | 16.97 (45.42) | loss |
| slice-text | 2 | 10447.67 | 30738.55 | +204.11 [+150.60, +233.59] | +191.87 | +211.86 | 17.16 (41.77) | 15.82 (79.85) | loss |
| vector-null | 1 | 4516.76 | 839.63 | -81.81 [-83.97, -79.60] | -80.51 | -81.45 | 11.94 (70.59) | 18.41 (72.49) | gain |
| vector-null | 2 | 3739.02 | 647.85 | -80.05 [-84.73, -78.47] | -80.92 | -81.15 | 13.63 (62.17) | 15.33 (72.65) | gain |
| vector-text | 1 | 9976.24 | 3195.94 | -67.78 [-73.36, -61.37] | -68.90 | -67.39 | 21.60 (47.19) | 13.15 (36.25) | gain |
| vector-text | 2 | 9177.24 | 3144.21 | -66.23 [-68.00, -60.03] | -66.70 | -63.29 | 12.61 (44.23) | 25.08 (52.71) | gain |
| batch-null | 1 | 6673.70 | 1088.78 | -84.90 [-86.81, -81.86] | -84.98 | -85.86 | 12.24 (62.27) | 11.75 (44.29) | gain |
| batch-null | 2 | 5465.97 | 791.64 | -84.26 [-86.81, -82.52] | -85.21 | -85.66 | 17.73 (66.23) | 25.30 (68.82) | gain |
| batch-text | 1 | 12219.85 | 2301.20 | -79.96 [-82.60, -77.81] | -79.85 | -80.55 | 12.42 (48.26) | 13.66 (44.68) | gain |
| batch-text | 2 | 10464.76 | 2106.19 | -79.68 [-83.00, -73.58] | -79.50 | -78.99 | 16.30 (49.50) | 21.91 (54.01) | gain |

### Unchanged develop and the guard

[Raw samples](direct.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 31.60 | 31.15 | -5.28 [-13.42, +1.78] | -13.94 | +0.49 | 12.29 (79.96) | 1.46 (62.20) | unresolved |
| take-null | 2 | 31.06 | 30.71 | -1.16 [-2.26, +1.17] | -0.78 | -0.91 | 2.88 (6.65) | 2.21 (6.25) | unresolved |
| take-text | 1 | 441.25 | 421.93 | -4.62 [-9.35, +4.08] | -12.04 | +0.28 | 18.43 (68.72) | 8.86 (52.11) | unresolved |
| take-text | 2 | 354.27 | 366.80 | +3.06 [+1.40, +5.25] | +3.07 | +3.10 | 2.43 (40.30) | 4.20 (11.59) | unresolved |
| get-null | 1 | 174.21 | 176.13 | -4.29 [-12.21, +14.93] | -1.52 | +0.31 | 21.25 (49.33) | 8.63 (73.86) | unresolved |
| get-null | 2 | 159.13 | 158.21 | -1.05 [-1.64, -0.48] | -1.23 | -0.76 | 1.97 (48.75) | 1.57 (9.38) | unresolved |
| get-text | 1 | 400.99 | 354.72 | -8.24 [-15.25, -0.10] | -8.02 | -4.55 | 13.74 (74.09) | 12.57 (40.68) | unresolved |
| get-text | 2 | 320.08 | 320.44 | -0.01 [-3.60, +2.91] | -0.44 | +0.87 | 2.38 (110.33) | 2.66 (19.31) | unresolved |
| item-null | 1 | 218.61 | 174.17 | -21.47 [-26.06, -15.16] | -23.35 | -17.81 | 9.17 (48.01) | 6.06 (19.80) | gain |
| item-null | 2 | 192.92 | 161.50 | -16.33 [-16.69, -15.50] | -16.58 | -16.21 | 1.76 (15.09) | 1.18 (7.71) | gain |
| item-text | 1 | 393.14 | 345.31 | -15.56 [-18.25, -3.79] | -19.23 | -7.25 | 20.00 (81.74) | 7.85 (33.14) | gain |
| item-text | 2 | 334.84 | 318.53 | -4.60 [-9.19, -3.12] | -5.44 | -4.57 | 3.52 (109.30) | 1.93 (8.98) | gain |
| slice-null | 1 | 15411.59 | 14413.49 | -3.49 [-11.53, +2.93] | -7.21 | -1.03 | 12.58 (40.59) | 4.22 (29.62) | unresolved |
| slice-null | 2 | 12670.63 | 12681.00 | -0.10 [-1.51, +0.98] | -0.15 | +0.57 | 1.99 (17.10) | 2.11 (9.53) | unresolved |
| slice-text | 1 | 27725.90 | 25766.96 | -6.89 [-14.37, +0.36] | -4.57 | -2.49 | 16.38 (53.16) | 7.82 (24.04) | unresolved |
| slice-text | 2 | 22179.57 | 22627.08 | +1.86 [-2.37, +3.51] | +0.60 | +2.22 | 2.87 (44.78) | 3.93 (10.18) | unresolved |
| vector-null | 1 | 600.90 | 586.61 | -2.83 [-15.16, +3.86] | -4.52 | +0.87 | 9.13 (72.29) | 3.91 (33.63) | unresolved |
| vector-null | 2 | 566.30 | 562.55 | -1.03 [-1.82, +0.36] | -1.17 | -0.40 | 2.36 (26.51) | 1.98 (5.76) | unresolved |
| vector-text | 1 | 2745.30 | 2476.58 | -4.03 [-16.55, +2.30] | -7.72 | +0.67 | 18.58 (57.83) | 8.30 (48.94) | unresolved |
| vector-text | 2 | 2341.39 | 2347.73 | +0.67 [-1.73, +1.91] | +0.32 | +0.72 | 1.97 (53.44) | 1.58 (11.49) | unresolved |
| batch-null | 1 | 716.95 | 708.86 | -5.74 [-15.42, +2.62] | -4.56 | -1.76 | 18.93 (72.71) | 4.71 (44.36) | unresolved |
| batch-null | 2 | 692.88 | 679.25 | -1.79 [-3.01, +0.18] | -1.25 | -1.99 | 1.48 (5.60) | 2.22 (5.63) | unresolved |
| batch-text | 1 | 1655.38 | 1634.25 | -1.93 [-11.77, +13.66] | -5.02 | +0.11 | 6.35 (41.32) | 4.98 (82.83) | unresolved |
| batch-text | 2 | 1572.55 | 1578.59 | +0.14 [-0.88, +1.70] | -0.02 | +0.90 | 1.53 (66.82) | 1.91 (7.48) | unresolved |

### Additional 0.5.1 and guard comparison

[Raw samples](repeat.csv)

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 39.96 | 33.10 | -9.92 [-25.84, -2.57] | -14.44 | -9.96 | 9.79 (42.41) | 29.15 (69.22) | gain |
| take-null | 2 | 36.04 | 30.77 | -15.53 [-16.01, -14.55] | -14.26 | -15.91 | 1.09 (27.08) | 2.51 (43.96) | gain |
| take-text | 1 | 494.04 | 481.15 | -3.30 [-12.59, +1.19] | -13.24 | +2.77 | 20.30 (54.60) | 26.88 (52.32) | unresolved |
| take-text | 2 | 382.45 | 368.75 | -2.99 [-6.67, +6.07] | -1.26 | -2.80 | 6.32 (53.73) | 2.92 (94.78) | unresolved |
| get-null | 1 | 219.81 | 211.56 | -4.20 [-18.43, +6.16] | -8.72 | -7.53 | 14.15 (53.28) | 33.41 (71.89) | unresolved |
| get-null | 2 | 176.55 | 160.68 | -9.26 [-12.46, -7.46] | -8.38 | -9.62 | 3.53 (22.06) | 2.64 (50.58) | unresolved |
| get-text | 1 | 483.05 | 382.77 | -18.17 [-29.42, -5.82] | -26.12 | -12.92 | 14.55 (43.32) | 17.21 (89.09) | gain |
| get-text | 2 | 401.96 | 321.38 | -18.74 [-24.81, -12.16] | -19.19 | -19.31 | 5.41 (48.37) | 1.23 (78.53) | gain |
| item-null | 1 | 240.17 | 188.16 | -14.28 [-35.50, -8.07] | -17.81 | -22.68 | 21.54 (66.42) | 27.06 (71.65) | gain |
| item-null | 2 | 199.26 | 162.66 | -16.97 [-24.51, -15.58] | -16.27 | -18.54 | 2.26 (47.64) | 2.11 (48.45) | gain |
| item-text | 1 | 490.32 | 401.69 | -15.07 [-33.89, -4.74] | -22.74 | -12.90 | 11.79 (45.84) | 20.16 (37.08) | gain |
| item-text | 2 | 409.49 | 322.22 | -20.27 [-22.08, -17.60] | -21.00 | -20.12 | 4.49 (47.88) | 3.65 (65.85) | gain |
| slice-null | 1 | 377.36 | 17079.73 | +3968.76 [+3414.54, +4409.26] | +3946.20 | +3827.50 | 15.48 (59.66) | 26.09 (54.39) | loss |
| slice-null | 2 | 342.87 | 13071.94 | +3707.15 [+3671.92, +3975.39] | +3787.41 | +3691.87 | 1.78 (29.29) | 2.51 (52.38) | loss |
| slice-text | 1 | 9999.60 | 27184.62 | +183.71 [+148.95, +211.43] | +174.56 | +185.28 | 16.78 (41.83) | 15.05 (51.97) | loss |
| slice-text | 2 | 7997.82 | 23280.27 | +193.91 [+184.77, +209.60] | +194.19 | +192.32 | 4.44 (13.82) | 3.30 (33.08) | loss |
| vector-null | 1 | 3548.50 | 645.11 | -80.37 [-85.27, -78.32] | -80.69 | -81.63 | 14.21 (82.35) | 25.96 (67.11) | gain |
| vector-null | 2 | 2991.78 | 572.99 | -80.71 [-81.03, -80.22] | -80.61 | -80.85 | 2.23 (56.09) | 3.39 (63.60) | gain |
| vector-text | 1 | 8938.39 | 2706.16 | -66.57 [-71.97, -65.04] | -69.50 | -67.10 | 26.95 (53.40) | 8.42 (86.29) | gain |
| vector-text | 2 | 7202.96 | 2390.67 | -67.01 [-67.88, -65.69] | -66.63 | -66.62 | 4.73 (30.17) | 2.22 (49.57) | gain |
| batch-null | 1 | 5414.48 | 819.15 | -84.21 [-87.33, -82.93] | -85.71 | -84.59 | 9.53 (45.97) | 32.99 (77.74) | gain |
| batch-null | 2 | 4514.61 | 682.07 | -84.74 [-84.96, -84.51] | -84.80 | -84.99 | 1.83 (47.35) | 3.47 (59.15) | gain |
| batch-text | 1 | 9659.29 | 1739.68 | -80.58 [-83.02, -77.63] | -81.22 | -79.89 | 12.67 (44.94) | 12.94 (69.49) | gain |
| batch-text | 2 | 8018.51 | 1596.51 | -79.91 [-80.99, -79.06] | -79.83 | -80.23 | 6.00 (42.40) | 3.19 (50.24) | gain |

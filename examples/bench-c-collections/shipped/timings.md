# Paired results

The host was a shared i7-7700K. All samples ran on CPU 2 on 28 December
2026. CPU 2 and its sibling CPU 6 were 5.65% and 3.04% busy in the
five seconds before starting the checks. During storage sampling at 100 ms the
sibling was busier. We retained that series and repeated both groups
at 18 ms on the same binaries after the two CPUs fell to 3.03% and
4.52% busy over five seconds. See the [original](results/provenance.json)
and [repeat](repeat/results/provenance.json) build and load records.
The table gives Linux load
averages over 1, 5 and 15 minutes. Sibling activity uses the change in
CPU ticks excluding idle and I/O wait over each series, including
the separate Valgrind and count checks in the sampler.

A (0.5.1) and B (develop) are median wall ns per call across 32 launches each. The paired
column shows median change with quartiles. ABBA and BAAB show medians
by launch order. Noise is same-build p90. Agree counts rounds in the
median direction. CPU repeats the pairing on thread CPU time. Off CPU
is the p90 of 100 × (1 − thread CPU / wall) across 64 launches. The
clocks bracket slightly different intervals so values near zero can be
negative. Open marks cases that did not clear the [rule](README.md#timing-protocol) in that window.

| Group and target (ms) | UTC | Start load | End load | Sibling busy |
|---|---|---:|---:|---:|
| storage-18 | 06:44:13–06:44:58 | 4.56 / 5.69 / 6.65 | 2.87 / 5.08 / 6.40 | 1.39% |
| callbacks-18 | 06:44:58–06:45:12 | 2.87 / 5.08 / 6.40 | 2.54 / 4.90 / 6.31 | 3.63% |
| storage-100 | 06:45:12–06:48:55 | 2.54 / 4.90 / 6.31 | 4.90 / 4.47 / 5.80 | 14.53% |
| callbacks-100 | 06:48:55–06:50:17 | 4.90 / 4.47 / 5.80 | 2.83 / 3.93 / 5.49 | 3.56% |
| storage-18 repeat | 06:53:01–06:53:46 | 2.45 / 3.46 / 5.07 | 1.88 / 3.16 / 4.89 | 4.68% |
| callbacks-18 repeat | 06:53:46–06:53:59 | 1.88 / 3.16 / 4.89 | 1.69 / 3.06 / 4.83 | 3.54% |

## Storage at 18 ms

[Raw times](results/storage-18/samples.csv) · [Counts](results/storage-18/counts.csv) · [Summary](results/storage-18/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Take | No | 17.18 | 13.84 | -19.29 [-20.28, -18.46] | -18.66 / -20.08 | 21.38 | 15/16 | -19.28 | 0.01 | Open |
| Take | Yes | 44.09 | 33.36 | -24.06 [-25.41, -21.34] | -23.99 / -24.06 | 23.32 | 16/16 | -24.06 | 0.02 | Faster |
| Get | No | 7.35 | 2.93 | -60.37 [-60.76, -59.91] | -60.20 / -60.40 | 5.14 | 16/16 | -60.37 | 0.02 | Faster |
| Get | Yes | 23.71 | 22.57 | -4.87 [-5.48, -3.60] | -3.94 / -5.35 | 7.66 | 14/16 | -4.85 | 0.01 | Open |
| Put 0 | No | 8.05 | 8.26 | +2.22 [+1.33, +2.90] | +1.53 / +2.40 | 6.64 | 13/16 | +2.22 | 0.01 | Open |
| Put 0 | Yes | 8.05 | 8.28 | +2.27 [+0.74, +3.97] | +2.60 / +2.20 | 3.94 | 12/16 | +2.27 | 0.01 | Open |
| Put 16 | No | 50.84 | 53.13 | +4.75 [+3.36, +5.29] | +4.72 / +4.88 | 11.08 | 15/16 | +4.74 | 0.00 | Open |
| Put 16 | Yes | 730.49 | 725.03 | -0.56 [-1.52, -0.14] | -0.76 / -0.33 | 7.07 | 13/16 | -0.56 | 0.01 | Open |
| Vector 0 | No | 3.84 | 1.84 | -52.11 [-52.77, -51.87] | -52.25 / -51.98 | 6.88 | 16/16 | -52.11 | 0.01 | Faster |
| Vector 0 | Yes | 3.84 | 1.84 | -51.89 [-52.41, -51.37] | -51.98 / -51.79 | 9.60 | 16/16 | -51.89 | 0.01 | Faster |
| Vector 16 | No | 79.00 | 58.31 | -26.38 [-27.00, -25.38] | -26.45 / -26.38 | 7.60 | 16/16 | -26.38 | 0.00 | Faster |
| Vector 16 | Yes | 758.93 | 716.47 | -5.33 [-6.26, -1.56] | -5.33 / -5.29 | 16.43 | 12/16 | -5.42 | 0.02 | Open |

## Callbacks at 18 ms

[Raw times](results/callbacks-18/samples.csv) · [Counts](results/callbacks-18/counts.csv) · [Summary](results/callbacks-18/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | No | 4.58 | 4.63 | +1.24 [+0.32, +3.16] | +2.91 / +0.78 | 8.39 | 14/16 | +1.20 | 0.02 | Open |
| Item | Yes | 5.68 | 5.32 | -5.55 [-6.70, -3.16] | -3.90 / -6.22 | 10.60 | 15/16 | -5.55 | 0.03 | Open |
| Batch | No | 18.35 | 21.22 | +15.56 [+14.63, +20.17] | +15.04 / +19.51 | 9.19 | 16/16 | +15.57 | 0.02 | Slower |
| Batch | Yes | 32.95 | 26.16 | -20.25 [-21.39, -18.95] | -19.83 / -20.24 | 6.08 | 16/16 | -20.23 | 0.05 | Faster |

## Storage at 100 ms

[Raw times](results/storage-100/samples.csv) · [Counts](results/storage-100/counts.csv) · [Summary](results/storage-100/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Take | No | 18.03 | 14.43 | -20.56 [-23.73, -18.02] | -19.69 / -20.92 | 23.30 | 16/16 | -20.56 | 0.02 | Open |
| Take | Yes | 46.80 | 34.67 | -24.73 [-30.85, -17.09] | -19.31 / -31.22 | 43.79 | 15/16 | -24.74 | 0.02 | Open |
| Get | No | 7.59 | 3.05 | -57.47 [-60.59, -53.65] | -54.78 / -59.13 | 28.19 | 16/16 | -57.46 | 0.01 | Faster |
| Get | Yes | 24.77 | 24.07 | -3.14 [-5.65, +1.29] | -2.33 / -4.07 | 24.82 | 10/16 | -3.14 | 0.01 | Open |
| Put 0 | No | 8.20 | 8.48 | +2.86 [+2.02, +4.38] | +2.51 / +3.15 | 10.96 | 13/16 | +3.18 | 0.03 | Open |
| Put 0 | Yes | 8.19 | 8.44 | +2.47 [+0.31, +3.70] | +2.47 / +2.13 | 8.48 | 12/16 | +2.47 | 0.01 | Open |
| Put 16 | No | 51.92 | 54.74 | +4.50 [+0.07, +12.96] | +3.73 / +5.26 | 32.81 | 12/16 | +4.53 | 0.03 | Open |
| Put 16 | Yes | 758.11 | 771.46 | +1.07 [-3.60, +3.04] | +1.40 / -0.31 | 35.27 | 10/16 | +1.09 | 0.01 | Open |
| Vector 0 | No | 4.06 | 1.97 | -49.54 [-53.10, -46.48] | -49.00 / -50.92 | 29.47 | 16/16 | -49.53 | 0.03 | Faster |
| Vector 0 | Yes | 3.95 | 1.92 | -51.35 [-52.56, -45.79] | -52.34 / -50.83 | 26.97 | 16/16 | -51.35 | 0.01 | Faster |
| Vector 16 | No | 82.41 | 59.80 | -26.70 [-32.87, -24.28] | -27.92 / -26.70 | 23.90 | 16/16 | -26.70 | 0.02 | Faster |
| Vector 16 | Yes | 781.03 | 738.19 | -5.23 [-6.99, -3.19] | -5.23 / -5.71 | 33.57 | 15/16 | -5.22 | 0.02 | Open |

## Callbacks at 100 ms

[Raw times](results/callbacks-100/samples.csv) · [Counts](results/callbacks-100/counts.csv) · [Summary](results/callbacks-100/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | No | 4.64 | 4.70 | +1.05 [+0.31, +3.01] | +1.78 / +0.40 | 7.24 | 15/16 | +1.04 | 0.01 | Open |
| Item | Yes | 5.78 | 5.45 | -5.28 [-6.79, -3.83] | -4.57 / -6.23 | 10.70 | 16/16 | -5.28 | 0.03 | Open |
| Batch | No | 18.59 | 21.48 | +16.33 [+13.88, +17.51] | +15.96 / +16.34 | 7.06 | 16/16 | +16.33 | 0.02 | Slower |
| Batch | Yes | 33.83 | 26.45 | -21.08 [-22.03, -19.07] | -21.40 / -21.08 | 8.47 | 16/16 | -21.08 | 0.03 | Faster |

## Storage repeat at 18 ms

[Raw times](repeat/results/storage-18/samples.csv) · [Counts](repeat/results/storage-18/counts.csv) · [Summary](repeat/results/storage-18/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Take | No | 17.33 | 13.86 | -19.77 [-21.09, -18.60] | -21.17 / -19.32 | 19.49 | 15/16 | -19.77 | 0.01 | Faster |
| Take | Yes | 44.17 | 33.32 | -24.56 [-26.45, -23.91] | -24.32 / -26.06 | 5.83 | 16/16 | -24.56 | 0.03 | Faster |
| Get | No | 7.36 | 2.93 | -60.14 [-60.47, -59.26] | -59.23 / -60.43 | 14.85 | 16/16 | -60.14 | 0.01 | Faster |
| Get | Yes | 23.98 | 22.62 | -5.55 [-6.31, -5.05] | -5.42 / -5.59 | 21.28 | 14/16 | -5.54 | 0.01 | Open |
| Put 0 | No | 8.05 | 8.28 | +3.14 [+2.48, +7.34] | +3.14 / +3.12 | 9.89 | 14/16 | +3.14 | 0.01 | Open |
| Put 0 | Yes | 8.05 | 8.28 | +3.15 [+2.48, +5.95] | +6.47 / +2.80 | 15.48 | 13/16 | +3.14 | 0.01 | Open |
| Put 16 | No | 50.90 | 53.37 | +4.68 [+3.99, +6.62] | +4.63 / +4.74 | 8.31 | 15/16 | +4.68 | 0.02 | Open |
| Put 16 | Yes | 729.77 | 724.43 | -0.45 [-1.43, +1.42] | -1.11 / +0.53 | 6.99 | 9/16 | -0.48 | 0.01 | Open |
| Vector 0 | No | 3.85 | 1.84 | -52.65 [-53.82, -51.64] | -53.58 / -51.84 | 15.24 | 16/16 | -52.65 | 0.01 | Faster |
| Vector 0 | Yes | 3.85 | 1.84 | -52.23 [-52.70, -50.54] | -51.71 / -52.45 | 31.22 | 16/16 | -52.21 | 0.01 | Faster |
| Vector 16 | No | 79.07 | 58.93 | -25.67 [-26.91, -24.58] | -26.18 / -25.46 | 10.64 | 16/16 | -25.68 | 0.01 | Faster |
| Vector 16 | Yes | 757.10 | 718.81 | -5.20 [-6.23, -4.36] | -6.46 / -4.76 | 44.03 | 13/16 | -5.15 | 0.01 | Open |

## Callbacks repeat at 18 ms

[Raw times](repeat/results/callbacks-18/samples.csv) · [Counts](repeat/results/callbacks-18/counts.csv) · [Summary](repeat/results/callbacks-18/summary.json)

| Call | Label | A ns | B ns | Paired % [Q1, Q3] | ABBA / BAAB % | Noise % | Agree | CPU % | Off CPU % | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | No | 4.55 | 4.62 | +1.25 [-3.51, +2.26] | +0.65 / +1.90 | 18.95 | 10/16 | +1.25 | 0.02 | Open |
| Item | Yes | 5.71 | 5.31 | -8.15 [-9.94, -5.68] | -9.85 / -6.30 | 12.45 | 15/16 | -7.96 | 0.01 | Open |
| Batch | No | 18.30 | 21.44 | +17.81 [+15.80, +26.45] | +17.78 / +19.32 | 10.63 | 16/16 | +18.10 | 0.02 | Slower |
| Batch | Yes | 33.04 | 26.27 | -20.13 [-20.72, -19.37] | -20.13 / -20.00 | 6.93 | 16/16 | -20.15 | 0.01 | Faster |

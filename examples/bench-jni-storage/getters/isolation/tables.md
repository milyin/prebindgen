# JNI storage after the getter change

[Findings and methods](README.md) · [Earlier mixed comparison](../tables.md)

A is the indicated control. B is the getter merge. Times are ns per public
call. Positive changes mean B took longer. Brackets give paired intervals.
AB and BA split changes by launch order. Repeat columns show the median
(maximum) absolute percentage change between the same build's two launches
per round. Each decision uses both series for that window.

## Mixed against preceding develop

[Raw batches](mixed.csv) · [Host samples](mixed-load.csv)

### Mixed against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.25 | 28.33 | +0.32 [+0.08, +1.17] | +0.82 | +0.30 | 0.86 (2.51) | 0.49 (4.07) | unresolved |
| take-null | 2 | 28.64 | 28.96 | +0.71 [-1.08, +3.56] | +0.54 | +2.32 | 1.79 (11.83) | 1.84 (40.59) | unresolved |
| take-text | 1 | 155.99 | 154.17 | -1.12 [-2.58, -0.04] | -1.10 | -1.12 | 1.05 (5.95) | 0.53 (8.12) | unresolved |
| take-text | 2 | 156.43 | 155.15 | -0.49 [-1.13, +0.17] | -0.60 | -0.79 | 0.43 (5.37) | 0.98 (67.21) | unresolved |
| get-null | 1 | 155.92 | 150.69 | -3.50 [-3.68, -2.42] | -3.51 | -3.64 | 0.21 (2.95) | 0.26 (10.54) | gain |
| get-null | 2 | 157.09 | 151.79 | -3.50 [-4.00, -2.26] | -3.93 | -3.37 | 0.64 (2.79) | 1.22 (78.78) | gain |
| get-text | 1 | 320.55 | 318.94 | -2.50 [-4.26, -0.48] | -0.85 | -1.46 | 5.87 (8.28) | 1.04 (6.13) | unresolved |
| get-text | 2 | 320.43 | 319.49 | +0.31 [-0.71, +2.02] | -0.38 | +0.14 | 0.82 (20.74) | 0.79 (52.91) | unresolved |
| item-null | 1 | 159.54 | 162.20 | +2.20 [+0.70, +2.48] | +1.69 | +1.38 | 0.63 (3.65) | 2.02 (4.98) | loss |
| item-null | 2 | 160.76 | 164.39 | +2.44 [+0.71, +3.71] | +2.00 | +2.52 | 0.57 (3.42) | 1.17 (50.69) | loss |
| item-text | 1 | 320.05 | 320.63 | -0.39 [-2.44, +2.15] | +0.37 | -0.17 | 1.92 (7.26) | 0.82 (8.42) | unresolved |
| item-text | 2 | 320.38 | 322.19 | +1.30 [+0.53, +3.70] | +1.17 | +0.63 | 0.51 (3.97) | 0.96 (52.10) | unresolved |
| slice-null | 1 | 298.64 | 291.00 | -2.66 [-3.46, -1.31] | -3.03 | -2.24 | 1.05 (8.88) | 0.85 (7.03) | unresolved |
| slice-null | 2 | 312.75 | 307.41 | -1.87 [-3.11, +1.90] | -2.54 | -1.53 | 1.46 (9.62) | 1.26 (53.88) | unresolved |
| slice-text | 1 | 4144.06 | 4133.88 | -0.11 [-0.45, +0.56] | -0.18 | -0.12 | 0.77 (3.64) | 0.64 (4.52) | unresolved |
| slice-text | 2 | 4170.53 | 4177.28 | -0.16 [-0.67, +1.57] | +0.38 | -0.45 | 1.15 (6.06) | 2.21 (47.73) | unresolved |
| vector-null | 1 | 562.76 | 564.88 | +0.80 [-0.11, +1.37] | +0.55 | +0.74 | 1.33 (10.63) | 0.71 (3.82) | unresolved |
| vector-null | 2 | 560.61 | 569.85 | +1.72 [+0.58, +5.57] | +1.47 | +1.99 | 1.53 (6.71) | 1.75 (50.13) | unresolved |
| vector-text | 1 | 2382.47 | 2395.32 | +0.55 [-0.53, +1.39] | +0.36 | +0.90 | 0.69 (3.77) | 0.36 (11.69) | unresolved |
| vector-text | 2 | 2391.35 | 2402.73 | +0.66 [+0.01, +3.40] | +0.68 | +0.57 | 0.74 (2.20) | 0.94 (50.71) | unresolved |
| batch-null | 1 | 697.65 | 694.93 | -0.56 [-1.80, +1.89] | +0.13 | -2.00 | 0.70 (2.81) | 3.78 (10.48) | unresolved |
| batch-null | 2 | 705.79 | 703.58 | +0.28 [-2.94, +1.63] | -0.63 | -0.67 | 1.98 (8.80) | 1.69 (59.44) | unresolved |
| batch-text | 1 | 1643.20 | 1638.66 | -0.41 [-1.25, +0.17] | -0.64 | -0.42 | 0.71 (2.99) | 0.75 (6.81) | unresolved |
| batch-text | 2 | 1659.42 | 1647.54 | -0.95 [-1.34, +0.77] | -0.47 | -1.34 | 1.64 (5.31) | 3.01 (50.28) | unresolved |

### Mixed against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.25 | 28.31 | +0.46 [+0.03, +0.81] | -0.04 | +0.95 | 1.18 (4.16) | 1.07 (4.49) | unresolved |
| take-null | 2 | 28.63 | 28.91 | +0.26 [-1.28, +4.02] | -0.42 | +2.19 | 3.07 (11.75) | 1.89 (41.48) | unresolved |
| take-text | 1 | 155.74 | 154.17 | -0.99 [-2.50, -0.23] | -1.09 | -1.04 | 1.11 (6.19) | 0.61 (6.00) | unresolved |
| take-text | 2 | 156.24 | 154.86 | -0.68 [-1.46, +1.13] | -0.65 | -0.99 | 0.38 (5.57) | 0.98 (67.21) | unresolved |
| get-null | 1 | 155.90 | 150.53 | -3.44 [-3.60, -2.97] | -3.51 | -3.51 | 0.17 (3.56) | 0.32 (5.61) | gain |
| get-null | 2 | 157.05 | 151.18 | -3.84 [-4.36, -2.16] | -3.98 | -3.79 | 0.71 (2.58) | 1.39 (55.08) | gain |
| get-text | 1 | 321.12 | 318.40 | -1.94 [-4.03, +0.13] | -0.28 | -1.37 | 5.08 (8.48) | 1.00 (10.28) | unresolved |
| get-text | 2 | 319.81 | 319.65 | +0.66 [-0.50, +1.59] | -0.21 | +0.13 | 0.79 (20.93) | 1.55 (84.56) | unresolved |
| item-null | 1 | 159.24 | 161.74 | +1.81 [+0.95, +2.49] | +1.55 | +1.40 | 0.58 (5.06) | 1.96 (4.99) | loss |
| item-null | 2 | 160.37 | 164.57 | +2.56 [+0.69, +3.34] | +2.00 | +2.41 | 0.82 (3.76) | 1.14 (51.46) | loss |
| item-text | 1 | 319.64 | 320.18 | -0.75 [-2.46, +2.09] | +0.44 | -0.27 | 2.71 (7.26) | 0.91 (12.26) | unresolved |
| item-text | 2 | 320.58 | 322.41 | +1.52 [+0.40, +3.77] | +1.48 | +0.54 | 0.78 (4.34) | 0.96 (52.10) | unresolved |
| slice-null | 1 | 299.71 | 291.12 | -2.15 [-3.69, -1.11] | -2.55 | -2.30 | 1.50 (8.48) | 0.82 (7.15) | unresolved |
| slice-null | 2 | 313.04 | 306.94 | -2.15 [-3.46, +1.94] | -2.65 | -1.49 | 1.53 (7.28) | 1.08 (53.88) | unresolved |
| slice-text | 1 | 4140.29 | 4136.51 | -0.10 [-0.24, +0.87] | -0.10 | -0.09 | 0.44 (4.28) | 0.84 (5.29) | unresolved |
| slice-text | 2 | 4171.08 | 4181.89 | +0.34 [-0.84, +2.22] | +0.40 | -0.40 | 1.48 (6.06) | 2.24 (47.73) | unresolved |
| vector-null | 1 | 561.87 | 564.39 | +0.56 [-0.57, +1.35] | +0.76 | +0.56 | 1.14 (10.20) | 0.53 (5.66) | unresolved |
| vector-null | 2 | 559.49 | 572.95 | +1.90 [+0.15, +5.56] | +1.99 | +2.14 | 1.89 (7.46) | 2.50 (51.36) | unresolved |
| vector-text | 1 | 2384.06 | 2392.14 | +0.46 [-0.21, +1.24] | +0.19 | +0.86 | 0.54 (3.77) | 0.33 (11.69) | unresolved |
| vector-text | 2 | 2391.91 | 2403.04 | +0.56 [-0.19, +4.43] | +0.73 | +0.21 | 0.82 (2.54) | 0.95 (51.35) | unresolved |
| batch-null | 1 | 699.26 | 694.94 | -0.80 [-3.09, +0.99] | +0.02 | -2.07 | 0.74 (24.80) | 4.07 (10.48) | unresolved |
| batch-null | 2 | 708.04 | 708.01 | +0.07 [-2.74, +2.24] | -1.99 | -0.95 | 1.87 (8.80) | 1.64 (51.83) | unresolved |
| batch-text | 1 | 1643.72 | 1637.68 | -0.72 [-1.69, +0.35] | -0.61 | -0.37 | 0.92 (2.99) | 1.21 (43.35) | unresolved |
| batch-text | 2 | 1662.83 | 1649.94 | -0.38 [-1.22, +0.75] | -0.26 | -1.12 | 1.52 (5.31) | 2.58 (49.37) | unresolved |

## Vector against preceding develop

[Raw batches](direct-vector.csv) · [Host samples](direct-vector-load.csv)

### Vector against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 1226.23 | 1234.67 | +0.63 [-1.02, +1.63] | +1.35 | +0.20 | 1.21 (5.67) | 1.08 (2.10) | unresolved |
| vector-null | 2 | 1221.09 | 1225.95 | +0.20 [-1.04, +1.43] | +0.43 | +0.48 | 0.59 (3.39) | 1.02 (4.07) | unresolved |
| vector-text | 1 | 4666.27 | 4655.84 | -0.09 [-0.85, +0.92] | +0.03 | -0.46 | 0.71 (3.29) | 0.79 (2.90) | unresolved |
| vector-text | 2 | 4679.24 | 4670.82 | +0.06 [-1.01, +0.73] | -0.44 | -0.03 | 1.05 (3.94) | 1.28 (2.42) | unresolved |

### Vector against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 1228.34 | 1234.53 | +0.60 [-1.14, +2.13] | +1.11 | +0.55 | 1.76 (5.36) | 1.37 (3.79) | unresolved |
| vector-null | 2 | 1221.54 | 1226.21 | +0.11 [-1.24, +1.67] | +0.61 | +0.06 | 0.67 (3.58) | 1.25 (2.95) | unresolved |
| vector-text | 1 | 4654.66 | 4655.45 | -0.30 [-1.20, +1.11] | -0.09 | -0.49 | 1.17 (2.89) | 1.03 (3.20) | unresolved |
| vector-text | 2 | 4672.25 | 4670.34 | -0.37 [-1.23, +0.67] | +0.11 | -0.32 | 1.35 (4.40) | 0.47 (4.15) | unresolved |

## Take against preceding develop

[Raw batches](direct-take.csv) · [Host samples](direct-take-load.csv)

### Take against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.18 | 27.98 | -0.57 [-4.38, +3.02] | -2.29 | +0.00 | 2.03 (32.88) | 3.54 (60.83) | unresolved |
| take-null | 2 | 27.86 | 27.56 | -0.01 [-1.71, +1.43] | +0.22 | -0.31 | 3.53 (6.89) | 1.63 (9.88) | unresolved |
| take-text | 1 | 155.96 | 154.30 | -1.10 [-3.43, +1.64] | -1.78 | -2.63 | 1.66 (37.19) | 2.21 (63.55) | unresolved |
| take-text | 2 | 156.07 | 154.11 | -2.20 [-3.63, -0.10] | -0.16 | -2.23 | 1.88 (8.21) | 2.30 (8.33) | unresolved |

### Take against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.13 | 27.20 | +0.49 [-2.77, +1.70] | +0.30 | +0.03 | 1.61 (38.26) | 3.15 (70.50) | unresolved |
| take-null | 2 | 27.21 | 27.20 | +0.45 [-2.51, +2.08] | -0.69 | +0.22 | 1.44 (6.00) | 0.86 (67.74) | unresolved |
| take-text | 1 | 155.01 | 153.25 | -1.61 [-3.39, +2.02] | -1.49 | -2.19 | 1.62 (37.33) | 2.82 (60.25) | unresolved |
| take-text | 2 | 155.09 | 153.17 | -2.23 [-3.63, +0.01] | -0.69 | -2.25 | 1.67 (8.54) | 2.13 (8.33) | unresolved |

## Vector against 0.5.1

[Raw batches](release-vector.csv) · [Host samples](release-vector-load.csv)

### Vector against 0.5.1 · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 2714.35 | 1236.59 | -55.54 [-56.03, -54.60] | -55.72 | -54.58 | 6.58 (15.39) | 0.86 (59.49) | gain |
| vector-null | 2 | 2708.53 | 1236.20 | -54.71 [-56.21, -53.94] | -54.14 | -54.70 | 2.10 (9.94) | 0.84 (12.43) | gain |
| vector-text | 1 | 6779.41 | 4706.22 | -30.87 [-31.43, -29.94] | -30.42 | -31.29 | 1.75 (39.94) | 0.82 (62.10) | gain |
| vector-text | 2 | 6804.74 | 4692.46 | -31.63 [-32.06, -30.53] | -31.34 | -31.08 | 2.89 (7.08) | 0.44 (14.96) | gain |

### Vector against 0.5.1 · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 2959.77 | 1238.75 | -58.18 [-58.75, -57.50] | -58.26 | -58.07 | 1.36 (5.51) | 1.10 (60.59) | gain |
| vector-null | 2 | 2953.43 | 1240.62 | -57.94 [-58.53, -57.54] | -58.19 | -57.80 | 1.68 (6.05) | 1.39 (11.79) | gain |
| vector-text | 1 | 6874.31 | 4710.14 | -31.48 [-32.14, -31.10] | -31.25 | -31.91 | 1.31 (17.33) | 0.97 (67.40) | gain |
| vector-text | 2 | 6892.49 | 4692.17 | -32.05 [-33.13, -30.99] | -32.23 | -31.57 | 3.48 (5.75) | 0.58 (14.10) | gain |

## Take against 0.5.1

[Raw batches](release-take.csv) · [Host samples](release-take-load.csv)

### Take against 0.5.1 · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 35.49 | 27.59 | -21.39 [-23.69, -19.53] | -21.87 | -22.00 | 2.91 (5.18) | 1.88 (9.88) | gain |
| take-null | 2 | 35.40 | 27.99 | -21.11 [-22.41, -19.93] | -21.36 | -21.78 | 2.15 (9.12) | 2.40 (6.98) | gain |
| take-text | 1 | 382.73 | 153.93 | -58.87 [-60.51, -58.24] | -59.89 | -59.07 | 2.74 (8.59) | 0.92 (12.46) | gain |
| take-text | 2 | 384.81 | 154.19 | -59.98 [-60.40, -59.03] | -60.03 | -59.83 | 1.62 (18.82) | 1.19 (6.75) | gain |

### Take against 0.5.1 · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 35.26 | 27.21 | -22.45 [-23.82, -20.13] | -22.77 | -22.47 | 1.65 (4.24) | 2.92 (8.93) | gain |
| take-null | 2 | 35.16 | 27.12 | -22.58 [-23.38, -21.94] | -22.52 | -22.63 | 2.02 (16.86) | 2.06 (7.66) | gain |
| take-text | 1 | 382.73 | 153.48 | -58.94 [-60.64, -58.34] | -59.97 | -59.23 | 2.63 (8.59) | 0.76 (8.90) | gain |
| take-text | 2 | 384.54 | 153.25 | -60.20 [-60.52, -59.31] | -60.18 | -60.12 | 1.62 (18.82) | 1.34 (8.24) | gain |

## Initial mixed run with competing builds against preceding develop

[Raw batches](initial.csv) · [Host samples](initial-load.csv)

### Initial mixed run with competing builds against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.73 | 28.74 | -0.19 [-2.18, +1.85] | +0.24 | +0.81 | 1.26 (43.40) | 1.16 (8.97) | unresolved |
| take-null | 2 | 28.39 | 28.60 | +0.64 [-2.09, +1.14] | +1.14 | -0.27 | 1.65 (12.52) | 1.26 (3.96) | unresolved |
| take-text | 1 | 158.38 | 156.93 | -1.25 [-4.59, +0.52] | -2.00 | -1.27 | 1.18 (71.76) | 1.35 (9.11) | unresolved |
| take-text | 2 | 159.31 | 157.74 | +1.31 [-2.79, +3.46] | -0.87 | -0.73 | 1.49 (11.08) | 3.59 (91.93) | unresolved |
| get-null | 1 | 158.48 | 153.34 | -3.71 [-4.64, -2.47] | -3.70 | -3.34 | 1.23 (67.77) | 1.86 (44.53) | gain |
| get-null | 2 | 159.98 | 153.64 | -4.23 [-12.59, -2.17] | -3.72 | -5.06 | 2.19 (83.45) | 1.63 (83.24) | gain |
| get-text | 1 | 329.35 | 325.46 | -0.44 [-5.08, +1.74] | -0.51 | -1.10 | 3.56 (80.79) | 1.99 (5.43) | unresolved |
| get-text | 2 | 332.76 | 326.94 | -2.13 [-6.46, +0.35] | -3.61 | -0.79 | 5.08 (27.89) | 1.00 (9.96) | unresolved |
| item-null | 1 | 163.09 | 165.83 | +1.00 [+0.38, +1.81] | +0.67 | +1.47 | 1.37 (63.49) | 1.44 (4.39) | loss |
| item-null | 2 | 164.34 | 166.77 | +1.43 [+0.15, +2.96] | +2.08 | +0.69 | 1.70 (6.05) | 0.90 (2.89) | loss |
| item-text | 1 | 326.79 | 328.18 | +0.93 [-5.90, +2.64] | +0.39 | +0.88 | 2.41 (82.94) | 1.23 (19.05) | unresolved |
| item-text | 2 | 329.64 | 329.36 | -0.40 [-4.13, +1.44] | -2.39 | +0.23 | 1.89 (83.46) | 0.86 (17.23) | unresolved |
| slice-null | 1 | 310.74 | 298.94 | -2.20 [-7.26, -1.33] | -2.66 | -2.05 | 1.44 (71.14) | 0.44 (15.39) | unresolved |
| slice-null | 2 | 302.79 | 297.13 | -1.83 [-3.91, +0.28] | -2.68 | -2.39 | 2.53 (11.45) | 3.27 (17.21) | unresolved |
| slice-text | 1 | 4285.71 | 4263.76 | +0.10 [-2.69, +0.91] | -1.57 | +0.98 | 1.75 (43.54) | 1.56 (5.19) | unresolved |
| slice-text | 2 | 4305.78 | 4301.76 | -0.81 [-3.61, +0.88] | -0.55 | -0.25 | 1.61 (26.87) | 1.44 (10.34) | unresolved |
| vector-null | 1 | 572.12 | 574.74 | +0.14 [-2.74, +1.85] | -1.08 | +1.11 | 1.46 (62.34) | 1.53 (7.30) | unresolved |
| vector-null | 2 | 569.74 | 576.24 | +0.29 [-0.64, +2.72] | +1.78 | +0.38 | 1.67 (10.41) | 2.38 (6.38) | unresolved |
| vector-text | 1 | 2435.66 | 2434.14 | -0.04 [-1.24, +1.70] | -0.56 | +0.75 | 1.10 (45.24) | 0.49 (5.51) | unresolved |
| vector-text | 2 | 2440.67 | 2451.88 | +0.07 [-0.69, +1.44] | +0.02 | +0.26 | 0.80 (7.55) | 0.85 (3.58) | unresolved |
| batch-null | 1 | 713.34 | 695.69 | -2.83 [-6.17, -0.67] | -3.35 | -3.03 | 2.67 (71.01) | 3.04 (7.22) | gain |
| batch-null | 2 | 708.07 | 701.31 | -1.45 [-3.33, -0.44] | -2.24 | -1.81 | 2.39 (26.70) | 2.75 (8.36) | gain |
| batch-text | 1 | 1687.62 | 1672.66 | -0.37 [-1.91, +0.22] | -1.22 | -0.66 | 1.46 (69.28) | 2.44 (5.08) | unresolved |
| batch-text | 2 | 1693.72 | 1692.34 | -0.47 [-1.52, +0.95] | -0.44 | -0.19 | 1.48 (16.95) | 2.31 (84.23) | unresolved |

### Initial mixed run with competing builds against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 28.72 | 28.66 | -0.38 [-4.70, +2.15] | -1.20 | +0.89 | 1.98 (46.43) | 1.24 (29.22) | unresolved |
| take-null | 2 | 28.51 | 28.65 | +0.82 [-2.97, +1.75] | +1.60 | -0.51 | 2.28 (39.49) | 1.54 (57.10) | unresolved |
| take-text | 1 | 158.16 | 156.53 | -1.51 [-4.18, +0.49] | -1.73 | -1.22 | 1.28 (71.76) | 1.39 (8.19) | unresolved |
| take-text | 2 | 158.74 | 157.22 | -0.87 [-2.63, +2.93] | -1.13 | -0.99 | 1.39 (11.08) | 1.99 (91.93) | unresolved |
| get-null | 1 | 158.02 | 152.93 | -3.64 [-4.31, -2.39] | -4.15 | -3.08 | 1.11 (67.77) | 1.33 (45.10) | gain |
| get-null | 2 | 159.26 | 152.96 | -3.72 [-6.04, -2.47] | -3.42 | -3.90 | 1.22 (83.45) | 0.57 (83.24) | gain |
| get-text | 1 | 328.62 | 324.45 | -1.26 [-5.18, +1.84] | -0.58 | -0.64 | 4.38 (79.08) | 2.13 (9.26) | unresolved |
| get-text | 2 | 333.35 | 327.38 | -2.31 [-5.18, +0.43] | -3.70 | -1.07 | 3.10 (16.33) | 1.07 (82.44) | unresolved |
| item-null | 1 | 162.47 | 165.29 | +1.28 [-0.12, +2.25] | +0.38 | +1.45 | 1.44 (60.47) | 1.94 (4.72) | unresolved |
| item-null | 2 | 163.74 | 165.91 | +1.12 [+0.31, +2.65] | +2.35 | +0.25 | 1.52 (74.90) | 0.97 (59.55) | unresolved |
| item-text | 1 | 325.96 | 328.47 | +1.44 [-7.69, +2.66] | +0.38 | +1.02 | 2.41 (80.14) | 2.01 (12.57) | unresolved |
| item-text | 2 | 329.03 | 328.63 | -0.40 [-3.44, +1.79] | -0.86 | -0.18 | 2.11 (12.01) | 0.87 (83.77) | unresolved |
| slice-null | 1 | 311.37 | 301.89 | -2.31 [-6.74, -0.94] | -2.27 | -2.36 | 2.08 (71.26) | 1.22 (14.69) | unresolved |
| slice-null | 2 | 303.17 | 298.15 | -2.73 [-4.69, +0.93] | -2.61 | -2.86 | 2.66 (83.37) | 3.12 (74.69) | unresolved |
| slice-text | 1 | 4287.01 | 4266.04 | -0.05 [-2.57, +0.41] | -1.27 | +0.56 | 1.41 (65.07) | 1.00 (3.44) | unresolved |
| slice-text | 2 | 4306.08 | 4307.09 | -1.07 [-4.97, +0.81] | -0.76 | +0.01 | 1.69 (21.61) | 1.74 (73.99) | unresolved |
| vector-null | 1 | 572.09 | 574.53 | -0.41 [-1.99, +1.80] | -0.66 | +0.80 | 1.80 (63.08) | 1.20 (6.64) | unresolved |
| vector-null | 2 | 569.67 | 576.99 | +0.40 [-3.72, +2.97] | +1.52 | +0.16 | 2.12 (72.64) | 2.81 (73.67) | unresolved |
| vector-text | 1 | 2438.58 | 2434.04 | +0.09 [-1.50, +1.54] | -0.68 | +0.75 | 1.33 (59.66) | 0.58 (5.51) | unresolved |
| vector-text | 2 | 2445.62 | 2455.02 | +0.28 [-1.33, +1.17] | +0.53 | +0.25 | 1.38 (50.47) | 1.04 (74.04) | unresolved |
| batch-null | 1 | 711.00 | 695.07 | -3.04 [-5.95, -0.63] | -3.09 | -2.40 | 3.30 (72.55) | 2.43 (7.68) | gain |
| batch-null | 2 | 709.90 | 700.90 | -1.91 [-4.06, -0.55] | -2.07 | -3.36 | 2.55 (83.14) | 3.33 (78.37) | gain |
| batch-text | 1 | 1683.07 | 1677.54 | -0.55 [-2.42, +0.39] | -1.19 | -0.59 | 1.20 (71.00) | 2.43 (3.69) | unresolved |
| batch-text | 2 | 1690.85 | 1696.99 | +0.13 [-1.95, +1.52] | +0.58 | -0.20 | 0.87 (86.83) | 2.27 (87.00) | unresolved |

## Initial vector run with competing builds against preceding develop

[Raw batches](initial-vector.csv) · [Host samples](initial-vector-load.csv)

### Initial vector run with competing builds against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 1212.12 | 1222.05 | +0.13 [-0.43, +1.12] | +0.23 | +0.79 | 1.09 (10.26) | 1.58 (3.01) | unresolved |
| vector-null | 2 | 1215.09 | 1222.47 | +0.62 [-0.21, +1.90] | +1.05 | +0.33 | 2.08 (12.09) | 0.80 (57.05) | unresolved |
| vector-text | 1 | 4654.92 | 4671.09 | +0.57 [-0.50, +0.68] | +0.54 | +0.44 | 1.20 (3.35) | 0.53 (1.80) | unresolved |
| vector-text | 2 | 4645.78 | 4669.01 | +0.58 [-0.73, +1.12] | +1.01 | -0.06 | 1.16 (40.53) | 0.85 (53.17) | unresolved |

### Initial vector run with competing builds against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| vector-null | 1 | 1208.81 | 1220.93 | +0.36 [-0.35, +1.03] | +0.65 | +0.10 | 1.23 (7.75) | 1.54 (3.67) | unresolved |
| vector-null | 2 | 1216.63 | 1222.47 | +1.11 [-0.25, +2.57] | +1.65 | +0.39 | 2.04 (4.29) | 1.71 (57.05) | unresolved |
| vector-text | 1 | 4653.49 | 4690.07 | +0.56 [-0.45, +1.31] | +0.35 | +0.90 | 1.33 (3.35) | 1.21 (6.63) | unresolved |
| vector-text | 2 | 4651.73 | 4653.87 | +0.56 [-0.85, +1.42] | +1.09 | -0.07 | 1.86 (40.57) | 1.08 (54.15) | unresolved |

## Initial take run with competing builds against preceding develop

[Raw batches](initial-take.csv) · [Host samples](initial-take-load.csv)

### Initial take run with competing builds against preceding develop · batches 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.68 | 27.72 | -0.14 [-4.10, +5.00] | +1.28 | -0.15 | 5.95 (37.45) | 1.91 (13.34) | unresolved |
| take-null | 2 | 27.85 | 27.60 | -0.12 [-10.48, +3.77] | -1.13 | +0.03 | 3.47 (48.94) | 2.17 (13.36) | unresolved |
| take-text | 1 | 158.46 | 158.46 | -0.31 [-2.86, +2.05] | +0.20 | -1.01 | 1.81 (43.00) | 2.04 (8.21) | unresolved |
| take-text | 2 | 159.09 | 158.40 | -0.18 [-3.64, +1.52] | -1.90 | +0.35 | 1.27 (42.86) | 4.59 (19.19) | unresolved |

### Initial take run with competing builds against preceding develop · batches 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| take-null | 1 | 27.18 | 27.35 | +0.63 [-0.46, +2.36] | +1.26 | +0.14 | 1.88 (50.59) | 1.56 (13.68) | unresolved |
| take-null | 2 | 27.29 | 27.29 | -0.20 [-1.86, +2.27] | -0.32 | -0.40 | 2.02 (36.03) | 0.90 (21.46) | unresolved |
| take-text | 1 | 157.72 | 156.73 | -1.01 [-2.95, +0.08] | -0.52 | -1.13 | 1.96 (43.00) | 1.89 (8.94) | unresolved |
| take-text | 2 | 158.09 | 157.18 | -0.84 [-2.76, +1.84] | -2.51 | -0.12 | 1.60 (44.50) | 4.67 (9.51) | unresolved |

## Host activity

Idle percentages use the change in idle ticks over the change in total
ticks between first and last samples. Busy counts samples with a compiler,
Cargo or more than one JVM.

| Samples | UTC range | Count | Busy | Load (min / median / max) | CPU 4 idle | CPU 0 idle |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [initial](initial-load.csv) | 07:52:08–07:55:32 | 102 | 81 | 2.84 / 3.99 / 4.49 | 0.53% | 86.49% |
| [mixed](mixed-load.csv) | 07:56:16–07:59:18 | 91 | 0 | 2.02 / 2.63 / 3.01 | 0.55% | 97.01% |
| [initial-vector](initial-vector-load.csv) | 07:59:19–07:59:59 | 21 | 2 | 2.05 / 2.24 / 2.35 | 2.37% | 93.64% |
| [initial-take](initial-take-load.csv) | 08:00:01–08:00:28 | 14 | 14 | 2.21 / 2.76 / 3.25 | 4.14% | 82.78% |
| [direct-vector](direct-vector-load.csv) | 08:07:38–08:08:19 | 21 | 0 | 1.23 / 1.33 / 1.69 | 2.53% | 97.67% |
| [direct-take](direct-take-load.csv) | 08:08:20–08:08:44 | 13 | 0 | 1.63 / 1.84 / 2.03 | 4.21% | 96.32% |
| [release-vector](release-vector-load.csv) | 08:08:44–08:09:23 | 20 | 0 | 1.62 / 1.77 / 2.03 | 2.61% | 97.98% |
| [release-take](release-take-load.csv) | 08:09:24–08:09:53 | 15 | 0 | 1.72 / 1.79 / 1.92 | 3.43% | 97.61% |

# 16-row write eligibility on the archived query attempts

Positive is slower on develop. Clears applies to one attempt. The decision table names the first two eligible attempt numbers for each rule.

## 106 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 (16) | 0x1690 (16) | 0x1d30 (48) | 0x13930 (48) | 0x15060 (32) |
| develop | 0x154d | 0x2231 | 0x74740 | 0x8b0d0 (16) | 0x1680 (0) | 0x1d40 (0) | 0x73ae0 (32) | 0x8b620 (32) |

Loaded legacy SHA-256 `169b63753b5a846a3edfcac5cf88a070a0c18466491dda3899d285c3085cb462`

Loaded develop SHA-256 `3a92e04d8505b444db23ad020e720a4fc23361ab0aa783332a29c23eaafd2f48`

### 106 heap attempt 1

2026-12-31T14:41:18Z quiet start to 2026-12-31T14:42:01Z. cpu7 averaged 23.28% busy, peak 93.20%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r2 text (55/144), r2 null (18/92), r3 text (25/126), r4 null (16/90), r4 text (22/147), r5 text (49/137), r5 null (31/98), r6 null (57/113), r7 text (137/147), r7 null (109/135), r8 null (19/95), r10 null (17/95), r11 text (33/138), r12 text (38/96), r14 text (61/147), r14 null (21/92), r15 null (86/124), r15 text (18/104).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.72 | 50.73 | +0.55 [-2.92, +2.02] | +0.55 | -0.84 | 9 | 26.87 | +0.55 | 0.01 | no |
| legacy → develop | put_slice | text | 739.94 | 746.24 | -0.00 [-5.21, +12.23] | -1.73 | +2.26 | 8 | 58.48 | -0.00 | 0.01 | no |

### 106 heap attempt 2

2026-12-31T14:42:11Z quiet start to 2026-12-31T14:42:53Z. cpu7 averaged 17.58% busy, peak 87.10%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 text (19/149), r1 text (40/153), r1 null (27/99), r2 text (41/106), r2 null (56/111), r3 null (108/124), r3 text (79/156), r5 text (19/159), r5 null (31/97), r6 text (15/133), r7 null (12/90), r9 text (79/118), r9 null (39/102).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.19 | 50.10 | +0.85 [-0.23, +4.97] | +0.04 | +7.30 | 11 | 32.96 | +0.85 | 0.01 | no |
| legacy → develop | put_slice | text | 737.88 | 747.64 | -0.20 [-2.51, +1.63] | -0.20 | -0.53 | 10 | 38.03 | -0.21 | 0.02 | no |

### 106 heap attempt 3

2026-12-31T14:48:58Z quiet start to 2026-12-31T14:49:40Z. cpu7 averaged 19.77% busy, peak 47.00%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 null (33/97), r0 text (39/152), r1 text (36/152), r1 null (30/97), r3 text (39/153), r4 null (40/101), r4 text (34/130), r5 text (44/137), r6 null (39/101), r7 text (42/153), r7 null (42/103), r8 text (36/152), r11 text (42/154), r12 text (49/138), r12 null (40/100), r13 text (47/100), r14 text (41/132).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.62 | 49.83 | +0.82 [-1.77, +9.38] | -0.82 | +1.50 | 9 | 40.67 | +0.83 | 0.01 | no |
| legacy → develop | put_slice | text | 777.46 | 752.10 | -6.57 [-21.27, +7.66] | -6.57 | -11.11 | 11 | 44.34 | -6.57 | 0.01 | no |

### 106 heap attempt 4

2026-12-31T14:49:55Z quiet start to 2026-12-31T14:50:39Z. cpu7 averaged 15.72% busy, peak 59.13%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 text (47/175), r1 text (17/159), r1 null (20/92), r2 text (33/130), r2 null (12/88), r6 text (54/141), r6 null (68/115), r9 text (32/136), r11 text (50/143), r11 null (34/95), r14 text (48/159), r14 null (38/102), r15 null (31/97), r15 text (63/145).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.75 | 49.96 | +0.60 [-0.37, +2.43] | +0.64 | +0.51 | 11 | 43.31 | +0.60 | 0.01 | no |
| legacy → develop | put_slice | text | 738.54 | 736.18 | -1.97 [-14.05, -0.01] | -6.89 | -0.35 | 12 | 45.40 | -1.95 | 0.02 | no |

### 106 heap attempt 5

2026-12-31T14:50:39Z quiet start to 2026-12-31T14:51:20Z. cpu7 averaged 2.36% busy, peak 8.24%. Whole series: eligible. Every interval: eligible.

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.91 | 49.33 | +0.76 [+0.25, +3.42] | +0.48 | +2.21 | 13 | 11.35 | +0.76 | 0.01 | no |
| legacy → develop | put_slice | text | 728.94 | 726.02 | +0.11 [-3.68, +3.39] | -2.25 | +2.51 | 9 | 7.40 | +0.10 | 0.01 | no |

### 106 heap attempt 6

2026-12-31T14:57:34Z quiet start to 2026-12-31T14:58:17Z. cpu7 averaged 5.18% busy, peak 29.79%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r4 text (42/141), r5 null (29/100), r6 text (19/126), r6 null (10/88).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.96 | 49.67 | +1.48 [+0.45, +3.64] | +1.79 | +1.44 | 14 | 15.07 | +1.80 | 0.02 | no |
| legacy → develop | put_slice | text | 730.46 | 727.51 | -0.33 [-1.24, +0.54] | -0.67 | -0.02 | 10 | 18.41 | -0.33 | 0.03 | no |

### 106 control attempt 1

2026-12-31T14:51:20Z quiet start to 2026-12-31T14:52:02Z. cpu7 averaged 12.08% busy, peak 69.23%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r3 text (42/152), r4 null (10/89), r5 text (25/145), r6 text (62/111), r6 null (41/107), r7 text (81/117), r7 null (79/126), r8 null (10/87), r8 text (18/144).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.11 | 49.69 | +1.16 [+0.16, +1.82] | +1.19 | +1.15 | 14 | 22.62 | +1.16 | 0.01 | no |
| legacy → develop | put_slice | text | 730.01 | 725.60 | -0.52 [-4.26, -0.11] | -0.78 | -0.43 | 12 | 15.65 | -0.52 | 0.03 | no |

### 106 control attempt 2

2026-12-31T14:52:22Z quiet start to 2026-12-31T14:53:06Z. cpu7 averaged 3.13% busy, peak 23.96%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r1 null (23/96), r2 null (9/87).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.72 | 49.07 | +0.83 [+0.22, +1.81] | +1.63 | +0.75 | 13 | 15.81 | +0.84 | 0.02 | no |
| legacy → develop | put_slice | text | 727.19 | 722.47 | -1.47 [-4.06, +0.55] | -1.47 | -1.15 | 9 | 8.59 | -1.08 | 0.02 | no |

### 106 control attempt 3

2026-12-31T14:58:17Z quiet start to 2026-12-31T14:58:59Z. cpu7 averaged 3.59% busy, peak 20.00%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r6 text (28/164), r6 null (18/90).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.53 | 48.84 | +0.39 [-0.80, +1.43] | +0.25 | +0.63 | 10 | 3.97 | +0.38 | 0.02 | no |
| legacy → develop | put_slice | text | 723.50 | 725.57 | +0.80 [+0.05, +2.78] | +1.06 | +0.75 | 12 | 7.88 | +0.73 | 0.02 | no |

## 119 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 (32) | 0x1690 (16) | 0x1d30 (48) | 0x13940 (0) | 0x15070 (48) |
| develop | 0x154d | 0x2231 | 0x74790 | 0x8b120 (32) | 0x1680 (0) | 0x1d40 (0) | 0x73b30 (48) | 0x8b670 (48) |

Loaded legacy SHA-256 `beedcccc98aa3f2c7ce7116840def4841e2b4179c78de203a354e6df73ef9cb5`

Loaded develop SHA-256 `f80ea48b90a78d12ddf13f59d109125c73e0e158984b52246e5da8f70d5bd500`

### 119 heap attempt 1

2026-12-31T14:54:42Z quiet start to 2026-12-31T14:55:26Z. cpu7 averaged 2.16% busy, peak 19.39%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r4 null (16/84), r14 null (10/91), r15 null (19/98).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.26 | 50.21 | -2.18 [-2.62, -1.83] | -2.06 | -2.19 | 16 | 12.98 | -2.18 | 0.05 | no |
| legacy → develop | put_slice | text | 743.33 | 737.98 | -0.78 [-1.91, +0.09] | -0.97 | -0.72 | 11 | 3.69 | -0.79 | 0.02 | no |

### 119 heap attempt 2

2026-12-31T15:00:26Z quiet start to 2026-12-31T15:01:09Z. cpu7 averaged 2.93% busy, peak 15.75%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r1 text (23/147), r1 null (11/81), r2 text (20/127), r2 null (11/91).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.31 | 50.08 | -2.55 [-2.82, -1.84] | -2.46 | -2.55 | 15 | 4.21 | -2.55 | 0.03 | no |
| legacy → develop | put_slice | text | 742.35 | 735.69 | -0.30 [-1.82, +1.27] | +0.09 | -0.31 | 9 | 10.84 | -0.30 | 0.02 | no |

### 119 control attempt 1

2026-12-31T14:55:26Z quiet start to 2026-12-31T14:56:09Z. cpu7 averaged 4.03% busy, peak 18.28%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r2 null (17/93), r9 null (11/91), r11 text (27/172).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.34 | 49.79 | -3.43 [-6.33, -2.88] | -3.23 | -3.80 | 16 | 11.02 | -3.44 | 0.01 | no |
| legacy → develop | put_slice | text | 739.22 | 732.78 | -0.58 [-1.35, +0.54] | -1.43 | +0.43 | 10 | 13.59 | -0.57 | 0.01 | no |

### 119 control attempt 2

2026-12-31T15:01:09Z quiet start to 2026-12-31T15:01:51Z. cpu7 averaged 4.86% busy, peak 30.34%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r9 text (44/157), r12 null (27/89).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.87 | 50.06 | -3.29 [-4.20, -3.00] | -3.30 | -3.22 | 15 | 7.73 | -3.29 | 0.03 | no |
| legacy → develop | put_slice | text | 742.07 | 736.48 | -0.37 [-2.68, -0.04] | -0.37 | -0.33 | 13 | 9.09 | -0.37 | 0.01 | no |

Among null groups in the whole-series-eligible archive, at least one side varied by more than 10% in 10/13 busy groups and 12/115 quiet groups.

## Decisions

| Source bytes | Caller | Label | Whole series | Every interval |
|---:|---|---|---|---|
| 106 | heap | null | inconclusive (5, 6) | fewer than two (5) |
| 106 | heap | text | inconclusive (5, 6) | fewer than two (5) |
| 106 | control | null | inconclusive (2, 3) | fewer than two (none) |
| 106 | control | text | inconclusive (2, 3) | fewer than two (none) |
| 119 | heap | null | inconclusive (1, 2) | fewer than two (none) |
| 119 | heap | text | inconclusive (1, 2) | fewer than two (none) |
| 119 | control | null | inconclusive (1, 2) | fewer than two (none) |
| 119 | control | text | inconclusive (1, 2) | fewer than two (none) |

# 16-row write eligibility on fresh attempts

Positive is slower on develop. Clears applies to one attempt. The decision table names the first two eligible attempt numbers for each rule.

## 106 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 (16) | 0x1690 (16) | 0x1d30 (48) | 0x13930 (48) | 0x15060 (32) |
| develop | 0x154d | 0x2231 | 0x74740 | 0x8b0d0 (16) | 0x1680 (0) | 0x1d40 (0) | 0x73ae0 (32) | 0x8b620 (32) |

Loaded legacy SHA-256 `19721c787e9f1a821d0b580570e1996af1ad0c29b417f5e92f7def0e35fb6e0f`

Loaded develop SHA-256 `38e037ffcdcd654b163831590f3ecaee582189d5572c2d4b204809559fce742f`

### 106 heap attempt 1

2026-12-31T17:40:07Z quiet start to 2026-12-31T17:40:51Z. cpu6 averaged 63.27% busy, peak 100.00%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 text (26/147), r1 text (45/99), r1 null (105/124), r2 text (82/135), r2 null (96/123), r3 null (69/115), r3 text (98/142), r4 null (112/131), r4 text (64/112), r5 text (89/116), r5 null (28/95), r6 null (14/89), r7 text (38/131), r7 null (83/118), r8 text (37/116), r9 text (52/120), r9 null (70/113), r10 text (57/141), r10 null (37/103), r11 text (138/180), r11 null (117/119), r12 text (118/118), r12 null (142/143), r13 text (95/97), r13 null (99/103), r14 text (143/144), r14 null (117/120), r15 null (142/144), r15 text (118/120).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 80.02 | 72.46 | -1.56 [-5.36, +8.53] | +0.45 | -3.72 | 10 | 26.91 | -1.54 | 19.57 | no |
| legacy → develop | put_slice | text | 1158.41 | 1081.15 | -2.08 [-8.22, +5.64] | -0.32 | -5.62 | 10 | 42.68 | -0.41 | 10.85 | no |

### 106 heap attempt 2

2026-12-31T17:47:30Z quiet start to 2026-12-31T17:48:12Z. cpu6 averaged 16.10% busy, peak 94.93%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 null (17/90), r0 text (28/93), r1 text (71/135), r1 null (40/102), r3 text (19/141), r4 null (15/88), r8 text (94/161), r9 text (131/138), r9 null (96/123).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.57 | 49.36 | -0.24 [-1.53, +0.29] | -0.49 | +0.05 | 9 | 21.74 | -0.23 | 0.01 | no |
| legacy → develop | put_slice | text | 733.43 | 733.21 | +0.87 [-0.59, +2.31] | +1.11 | +0.44 | 10 | 33.16 | +0.43 | 0.04 | no |

### 106 heap attempt 3

2026-12-31T17:48:14Z quiet start to 2026-12-31T17:48:56Z. cpu6 averaged 2.63% busy, peak 7.55%. Whole series: eligible. Every interval: eligible.

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.27 | 49.26 | +0.27 [-0.37, +1.05] | -0.18 | +0.81 | 10 | 2.77 | +0.26 | 0.01 | no |
| legacy → develop | put_slice | text | 730.87 | 729.43 | -0.61 [-2.99, +0.72] | -1.86 | +0.72 | 9 | 11.17 | -0.06 | 0.01 | no |

### 106 control attempt 1

2026-12-31T17:49:16Z quiet start to 2026-12-31T17:49:58Z. cpu6 averaged 11.44% busy, peak 73.50%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r9 null (17/92), r10 text (86/117), r10 null (63/104), r11 text (17/162), r11 null (18/90), r13 text (26/142), r14 text (20/142), r14 null (9/87), r15 null (11/88), r15 text (36/152).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.18 | 49.92 | +0.33 [-3.78, +5.00] | -0.45 | +2.29 | 8 | 18.81 | +0.32 | 0.01 | no |
| legacy → develop | put_slice | text | 747.28 | 743.88 | +1.07 [-1.34, +4.22] | -0.47 | +4.21 | 11 | 20.78 | +1.05 | 0.03 | no |

### 106 control attempt 2

2026-12-31T18:09:21Z quiet start to 2026-12-31T18:10:03Z. cpu6 averaged 7.60% busy, peak 41.74%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r1 text (18/158), r1 null (11/77), r4 null (9/87), r4 text (48/115), r5 text (42/153), r6 null (12/95), r13 text (19/145), r13 null (34/98).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.17 | 50.04 | +2.20 [+1.41, +3.54] | +1.70 | +2.33 | 15 | 11.85 | +2.21 | 0.02 | no |
| legacy → develop | put_slice | text | 734.73 | 723.16 | -0.51 [-2.20, +0.30] | -1.11 | -0.28 | 11 | 11.33 | -0.51 | 0.01 | no |

### 106 control attempt 3

2026-12-31T18:10:05Z quiet start to 2026-12-31T18:10:46Z. cpu6 averaged 9.71% busy, peak 58.18%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 text (43/117), r1 text (41/98), r10 text (14/120), r10 null (41/102), r11 null (64/110), r12 text (31/112), r12 null (35/112), r13 text (23/119).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.95 | 49.50 | +1.56 [+0.18, +3.29] | +1.91 | +1.48 | 12 | 16.51 | +1.54 | 0.03 | no |
| legacy → develop | put_slice | text | 741.21 | 723.81 | -1.74 [-2.85, +3.33] | -1.09 | -2.32 | 11 | 15.35 | -1.73 | 0.01 | no |

### 106 control attempt 4

2026-12-31T18:11:03Z quiet start to 2026-12-31T18:11:42Z. cpu6 averaged 34.65% busy, peak 80.47%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r0 null (103/128), r0 text (55/127), r1 text (23/107), r1 null (54/111), r2 text (29/129), r2 null (30/97), r3 null (13/89), r3 text (45/104), r4 null (57/111), r4 text (30/94), r5 text (52/123), r5 null (23/95), r6 text (39/122), r6 null (51/107), r7 text (65/114), r7 null (63/112), r8 null (37/98), r8 text (44/116), r9 text (28/92), r9 null (34/99), r10 text (38/89), r10 null (18/90), r11 text (37/94), r11 null (21/92), r12 text (20/88), r12 null (35/99), r13 text (24/132), r13 null (21/95), r14 text (17/90), r14 null (22/92), r15 text (18/107).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 57.36 | 59.35 | +1.65 [-4.93, +8.27] | -0.19 | +3.27 | 9 | 30.27 | +1.08 | 0.04 | no |
| legacy → develop | put_slice | text | 869.57 | 878.97 | +1.06 [-3.22, +7.59] | -0.92 | +5.68 | 8 | 28.92 | +3.58 | 0.03 | no |

### 106 control attempt 5

2026-12-31T18:17:05Z quiet start to 2026-12-31T18:17:46Z. cpu6 averaged 7.37% busy, peak 37.76%. Whole series: eligible. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r10 null (14/89), r11 text (18/125), r11 null (18/88), r12 text (21/106), r12 null (37/98), r13 text (27/127), r13 null (9/87), r14 text (28/145), r15 null (13/89), r15 text (32/131).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.92 | 49.23 | +0.14 [-5.81, +0.97] | +0.16 | +0.08 | 8 | 16.07 | +0.14 | 0.02 | no |
| legacy → develop | put_slice | text | 729.99 | 720.17 | -0.18 [-1.40, +2.99] | +0.30 | -1.28 | 8 | 21.24 | -0.18 | 0.02 | no |

### 106 control attempt 6

2026-12-31T18:17:49Z quiet start to 2026-12-31T18:18:28Z. cpu6 averaged 11.04% busy, peak 26.61%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r3 text (24/130), r4 text (30/131), r5 text (14/103), r6 text (15/104), r6 null (11/88), r7 text (18/142), r9 text (18/105), r9 null (17/90), r10 text (20/140), r11 text (35/139), r11 null (12/87), r13 text (15/127), r14 text (29/109), r14 null (15/88), r15 text (23/147).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.89 | 50.86 | +2.03 [-0.11, +5.38] | +1.86 | +3.38 | 12 | 9.87 | +2.03 | 0.01 | no |
| legacy → develop | put_slice | text | 774.82 | 785.64 | +0.40 [-3.40, +7.30] | -0.78 | +1.32 | 8 | 19.60 | +0.40 | 0.01 | no |

### 106 control attempt 7

2026-12-31T18:18:52Z quiet start to 2026-12-31T18:19:35Z. cpu6 averaged 1.78% busy, peak 5.95%. Whole series: eligible. Every interval: eligible.

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.04 | 49.29 | +0.29 [-0.40, +1.19] | -0.55 | +0.92 | 9 | 17.41 | +0.27 | 0.02 | no |
| legacy → develop | put_slice | text | 726.76 | 718.51 | -0.63 [-1.27, +0.01] | -0.42 | -1.00 | 12 | 2.96 | -0.68 | 0.02 | no |

## 119 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 (32) | 0x1690 (16) | 0x1d30 (48) | 0x13940 (0) | 0x15070 (48) |
| develop | 0x154d | 0x2231 | 0x74790 | 0x8b120 (32) | 0x1680 (0) | 0x1d40 (0) | 0x73b30 (48) | 0x8b670 (48) |

Loaded legacy SHA-256 `8c069a852486ed540febf9bb623881e5f1690611dd7c0f5f31d697119d221865`

Loaded develop SHA-256 `ce778ebc4dac297e9383fb32394ba54545183795fe99220fb8dceab89dd2b3a4`

### 119 heap attempt 1

2026-12-31T18:19:37Z quiet start to 2026-12-31T18:20:17Z. cpu6 averaged 12.31% busy, peak 44.86%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r3 text (32/116), r4 null (12/93), r4 text (19/111), r5 text (23/148), r6 text (25/131), r6 null (18/94), r7 text (19/108), r7 null (12/97), r8 null (48/107), r8 text (26/128), r12 text (37/118), r12 null (13/93), r13 text (24/113), r14 text (21/108), r14 null (25/98), r15 null (14/92), r15 text (20/87).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 53.21 | 51.23 | -2.22 [-3.37, +4.70] | +1.06 | -2.50 | 11 | 17.83 | -2.22 | 0.02 | no |
| legacy → develop | put_slice | text | 791.02 | 764.23 | -0.32 [-3.12, +0.28] | +0.08 | -0.59 | 10 | 16.62 | -0.32 | 0.03 | no |

### 119 heap attempt 2

2026-12-31T18:34:23Z quiet start to 2026-12-31T18:35:05Z. cpu6 averaged 17.95% busy, peak 59.66%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r1 text (51/148), r1 null (20/100), r2 null (13/91), r3 null (14/95), r3 text (56/165), r4 text (19/128), r5 text (51/109), r5 null (56/102), r6 text (69/116), r9 null (71/119), r10 null (46/107), r11 text (42/139), r11 null (13/92), r14 text (60/166), r14 null (16/94), r15 null (16/91).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 53.66 | 52.02 | -1.15 [-3.62, +1.91] | -1.78 | +1.50 | 10 | 24.02 | -1.15 | 0.01 | no |
| legacy → develop | put_slice | text | 782.09 | 753.76 | -2.01 [-8.95, +1.32] | -0.51 | -5.99 | 11 | 38.97 | -2.02 | 0.02 | no |

### 119 heap attempt 3

2026-12-31T18:42:11Z quiet start to 2026-12-31T18:42:53Z. cpu6 averaged 15.81% busy, peak 61.34%. Whole series: excluded. Every interval: excluded.

Intervals at or above 10% (busy/total ticks): r1 text (41/118), r5 text (41/158), r6 text (70/153), r8 text (41/137), r9 text (38/115), r9 null (34/102), r11 text (46/123), r11 null (73/119), r14 text (44/141), r14 null (27/100), r15 null (23/96).

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 52.73 | 51.27 | -2.83 [-3.89, -0.21] | -3.24 | -0.40 | 12 | 22.89 | -2.57 | 0.03 | no |
| legacy → develop | put_slice | text | 785.11 | 783.00 | -2.81 [-8.94, +1.21] | -2.16 | -4.91 | 10 | 40.83 | -2.81 | 0.02 | no |

Partial replay. No two-series decisions reported.

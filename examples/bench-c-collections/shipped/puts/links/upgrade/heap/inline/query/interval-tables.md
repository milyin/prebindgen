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

## 119 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 (32) | 0x1690 (16) | 0x1d30 (48) | 0x13940 (0) | 0x15070 (48) |
| develop | 0x154d | 0x2231 | 0x74790 | 0x8b120 (32) | 0x1680 (0) | 0x1d40 (0) | 0x73b30 (48) | 0x8b670 (48) |

Loaded legacy SHA-256 `8c069a852486ed540febf9bb623881e5f1690611dd7c0f5f31d697119d221865`

Loaded develop SHA-256 `ce778ebc4dac297e9383fb32394ba54545183795fe99220fb8dceab89dd2b3a4`

Partial replay. No two-series decisions reported.

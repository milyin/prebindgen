# Single reads and slice writes with the inline row clone

Trial includes the hint. Positive means slower on the right. Clears applies to one series.

## 106 source bytes

| Build | Loop | Label | C | Getter | Inner | Drop | Total |
|---|---|---|---:|---:|---:|---:|---:|
| legacy | single | null | 12 | 22 | 33 | 8 | 75 |
| legacy | single | text | 12 | 22 | 49 | 17 | 100 |
| legacy | conditional | null | 12 | 22 | 33 | 0 | 67 |
| legacy | conditional | text | 14 | 22 | 49 | 17 | 102 |
| legacy | run | null | 12 | 22 | 33 | 0 | 67 |
| legacy | run | text | 14 | 22 | 49 | 17 | 102 |
| develop | single | null | 12 | 33 | 0 | 13 | 58 |
| develop | single | text | 12 | 50 | 0 | 22 | 84 |
| develop | conditional | null | 12 | 33 | 0 | 0 | 45 |
| develop | conditional | text | 14 | 50 | 0 | 22 | 86 |
| develop | run | null | 11 | 33 | 0 | 0 | 44 |
| develop | run | text | 13 | 50 | 0 | 22 | 85 |
| trial | single | null | 12 | 29 | 0 | 13 | 54 |
| trial | single | text | 12 | 43 | 0 | 22 | 77 |
| trial | conditional | null | 12 | 29 | 0 | 0 | 41 |
| trial | conditional | text | 14 | 43 | 0 | 22 | 79 |
| trial | run | null | 11 | 29 | 0 | 0 | 40 |
| trial | run | text | 13 | 43 | 0 | 22 | 78 |

| Build | Getter (B) | Heap call | Control call | Entry (B) | Writer (B) | Loaded SHA-256 |
|---|---|---|---|---|---|---|
| legacy | 0x13b40 (230) | 0x157d | 0x24d3 | 0x14550 (196) | 0x14b10 (604) | 52eea0f1547bb357663a24fabcf03c1a65b41a345e2f6b741b2d4fcdde2b6e62 |
| develop | 0x73c40 (510) | 0x154d | 0x2231 | 0x74770 (315) | 0x8a730 (604) | d7eae3c6107626126561e1ee6250c5727524328d5a2540fc9e1e5daae05fef7f |
| trial | 0x73c20 (499) | 0x154d | 0x2231 | 0x74750 (315) | 0x8a6d0 (556) | 36407d477bc90b1ba624e32ca91027e27a1c75da75a5412d39e354acd4dd0074 |

| Build | Label | Instructions including entry | Stack | cmp/test | Conditional jumps | Calls | Returns |
|---|---|---:|---:|---:|---:|---:|---:|
| develop | null | 589 | 129 | 68 | 84 | 4 | 2 |
| develop | text | 1037 | 209 | 100 | 116 | 84 | 2 |
| trial | null | 509 | 49 | 68 | 84 | 4 | 2 |
| trial | text | 909 | 81 | 100 | 116 | 84 | 2 |

### ID 55 series 1 (quiet)

2026-12-29T16:25:07Z to 2026-12-29T16:27:02Z, cpu3 100.00% busy, cpu7 3.05% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.16 | 4.61 | -42.75 [-43.28, -41.89] | -43.05 | -42.44 | 16 | 10.19 | -42.74 | 0.01 | yes |
| legacy → trial | get | null | 8.16 | 4.14 | -48.77 [-49.50, -48.25] | -49.18 | -48.48 | 16 | 2.04 | -48.77 | 0.01 | yes |
| develop → trial | get | null | 4.61 | 4.14 | -9.96 [-12.61, -9.77] | -10.07 | -9.96 | 16 | 10.73 | -9.96 | 0.01 | no |
| legacy → develop | get | text | 25.02 | 22.00 | -12.19 [-12.39, -11.68] | -12.27 | -11.97 | 16 | 4.08 | -12.19 | 0.01 | yes |
| legacy → trial | get | text | 25.02 | 21.89 | -12.44 [-12.80, -12.22] | -12.41 | -12.52 | 16 | 1.87 | -12.44 | 0.02 | yes |
| develop → trial | get | text | 22.00 | 21.89 | -0.43 [-1.53, +0.05] | -0.05 | -0.75 | 11 | 4.28 | -0.43 | 0.02 | no |
| legacy → develop | get_conditional | null | 7.64 | 3.01 | -60.41 [-61.15, -59.85] | -60.39 | -60.41 | 16 | 10.52 | -60.41 | 0.02 | yes |
| legacy → trial | get_conditional | null | 7.64 | 2.59 | -66.15 [-66.57, -65.75] | -66.33 | -66.07 | 16 | 10.89 | -66.15 | 0.01 | yes |
| develop → trial | get_conditional | null | 3.01 | 2.59 | -14.74 [-15.16, -13.61] | -15.02 | -14.45 | 16 | 15.17 | -14.75 | 0.03 | no |
| legacy → develop | get_conditional | text | 25.36 | 21.92 | -13.62 [-14.14, -13.14] | -13.34 | -13.97 | 15 | 5.07 | -13.77 | 0.04 | yes |
| legacy → trial | get_conditional | text | 25.36 | 21.88 | -13.63 [-14.56, -13.16] | -13.54 | -14.07 | 16 | 3.70 | -13.62 | 0.01 | yes |
| develop → trial | get_conditional | text | 21.92 | 21.88 | -0.05 [-0.96, +0.54] | -0.05 | +0.33 | 8 | 3.14 | +0.08 | 0.02 | no |

### ID 55 series 2 (quiet)

2026-12-29T16:29:08Z to 2026-12-29T16:31:03Z, cpu3 100.00% busy, cpu7 6.98% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.26 | 4.69 | -43.24 [-43.61, -42.35] | -43.28 | -43.09 | 16 | 8.82 | -43.23 | 0.02 | yes |
| legacy → trial | get | null | 8.26 | 4.21 | -49.08 [-49.68, -48.25] | -49.33 | -48.56 | 16 | 5.45 | -49.14 | 0.02 | yes |
| develop → trial | get | null | 4.69 | 4.21 | -10.00 [-11.37, -9.36] | -10.00 | -9.96 | 16 | 5.61 | -10.13 | 0.01 | yes |
| legacy → develop | get | text | 25.55 | 22.49 | -12.17 [-12.92, -11.43] | -12.39 | -11.90 | 15 | 5.97 | -12.18 | 0.02 | yes |
| legacy → trial | get | text | 25.55 | 22.40 | -12.21 [-12.78, -11.28] | -11.89 | -12.69 | 16 | 5.13 | -12.21 | 0.01 | yes |
| develop → trial | get | text | 22.49 | 22.40 | -0.02 [-1.48, +1.53] | +0.60 | -0.76 | 8 | 5.97 | -0.02 | 0.01 | no |
| legacy → develop | get_conditional | null | 7.65 | 3.07 | -60.26 [-60.87, -59.60] | -60.02 | -60.46 | 16 | 5.68 | -60.26 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.65 | 2.61 | -66.28 [-66.65, -65.92] | -66.07 | -66.49 | 16 | 5.24 | -66.28 | 0.01 | yes |
| develop → trial | get_conditional | null | 3.07 | 2.61 | -15.33 [-15.92, -14.54] | -14.71 | -15.59 | 16 | 4.52 | -15.33 | 0.01 | yes |
| legacy → develop | get_conditional | text | 25.81 | 22.38 | -12.87 [-13.73, -11.58] | -13.06 | -12.76 | 16 | 5.41 | -12.87 | 0.02 | yes |
| legacy → trial | get_conditional | text | 25.81 | 22.46 | -13.28 [-15.25, -12.30] | -13.19 | -14.24 | 16 | 4.45 | -13.28 | 0.01 | yes |
| develop → trial | get_conditional | text | 22.38 | 22.46 | +0.21 [-1.93, +0.84] | -0.32 | +0.68 | 9 | 5.33 | +0.21 | 0.02 | no |

### ID 7 series 1 (quiet)

2026-12-29T16:33:19Z to 2026-12-29T16:34:16Z, cpu3 100.00% busy, cpu7 4.20% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.50 | 2.95 | -60.15 [-60.74, -58.77] | -60.06 | -60.27 | 16 | 29.09 | -60.15 | 0.02 | yes |
| legacy → trial | get | null | 7.50 | 3.00 | -59.61 [-60.20, -59.14] | -59.32 | -60.28 | 16 | 8.87 | -59.60 | 0.02 | yes |
| develop → trial | get | null | 2.95 | 3.00 | +1.56 [+0.47, +4.19] | +2.33 | +1.42 | 12 | 29.09 | +1.57 | 0.02 | no |
| legacy → develop | get | text | 24.92 | 22.02 | -11.71 [-13.41, -10.00] | -11.71 | -12.45 | 15 | 9.85 | -11.71 | 0.01 | yes |
| legacy → trial | get | text | 24.92 | 22.24 | -10.48 [-11.89, -6.73] | -11.13 | -10.03 | 16 | 12.24 | -10.48 | 0.01 | no |
| develop → trial | get | text | 22.02 | 22.24 | +1.09 [-0.06, +4.05] | +0.11 | +1.45 | 12 | 14.63 | +1.08 | 0.01 | no |

### ID 7 series 2 (quiet)

2026-12-29T16:35:48Z to 2026-12-29T16:36:46Z, cpu3 100.00% busy, cpu7 1.70% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.37 | 2.94 | -60.40 [-60.68, -60.02] | -60.49 | -60.26 | 16 | 6.36 | -60.40 | 0.01 | yes |
| legacy → trial | get | null | 7.37 | 2.99 | -59.64 [-59.96, -59.18] | -59.72 | -59.44 | 16 | 4.29 | -59.64 | 0.02 | yes |
| develop → trial | get | null | 2.94 | 2.99 | +1.93 [+0.86, +2.19] | +2.01 | +1.26 | 13 | 4.19 | +1.92 | 0.02 | no |
| legacy → develop | get | text | 24.79 | 21.72 | -12.29 [-12.70, -11.40] | -12.60 | -12.10 | 15 | 6.99 | -12.30 | 0.02 | yes |
| legacy → trial | get | text | 24.79 | 22.09 | -11.10 [-11.60, -10.29] | -11.19 | -10.91 | 15 | 7.33 | -11.10 | 0.02 | yes |
| develop → trial | get | text | 21.72 | 22.09 | +1.50 [+0.72, +2.17] | +1.46 | +1.55 | 12 | 7.32 | +1.50 | 0.01 | no |

## 119 source bytes

| Build | Loop | Label | C | Getter | Inner | Drop | Total |
|---|---|---|---:|---:|---:|---:|---:|
| legacy | single | null | 12 | 22 | 33 | 8 | 75 |
| legacy | single | text | 12 | 22 | 49 | 17 | 100 |
| legacy | conditional | null | 12 | 22 | 33 | 0 | 67 |
| legacy | conditional | text | 14 | 22 | 49 | 17 | 102 |
| legacy | run | null | 12 | 22 | 33 | 0 | 67 |
| legacy | run | text | 14 | 22 | 49 | 17 | 102 |
| develop | single | null | 12 | 33 | 0 | 13 | 58 |
| develop | single | text | 12 | 50 | 0 | 22 | 84 |
| develop | conditional | null | 12 | 33 | 0 | 0 | 45 |
| develop | conditional | text | 14 | 50 | 0 | 22 | 86 |
| develop | run | null | 11 | 33 | 0 | 0 | 44 |
| develop | run | text | 13 | 50 | 0 | 22 | 85 |
| trial | single | null | 12 | 29 | 0 | 13 | 54 |
| trial | single | text | 12 | 43 | 0 | 22 | 77 |
| trial | conditional | null | 12 | 29 | 0 | 0 | 41 |
| trial | conditional | text | 14 | 43 | 0 | 22 | 79 |
| trial | run | null | 11 | 29 | 0 | 0 | 40 |
| trial | run | text | 13 | 43 | 0 | 22 | 78 |

| Build | Getter (B) | Heap call | Control call | Entry (B) | Writer (B) | Loaded SHA-256 |
|---|---|---|---|---|---|---|
| legacy | 0x13b50 (230) | 0x157d | 0x24d3 | 0x14560 (196) | 0x14b20 (604) | 51715c6c86951901d522bfdc28f08fc31184fb49b47891b247565e4079c0029a |
| develop | 0x73c90 (510) | 0x154d | 0x2231 | 0x747c0 (315) | 0x8a780 (604) | fed0b509e55f786ea234c34d235a2055a3d9f579c19c9ca7fead0a795be84200 |
| trial | 0x73c70 (499) | 0x154d | 0x2231 | 0x747a0 (315) | 0x8a720 (556) | d455df5b8e0e818c6c33a14e0667e78d80c7d3336884177e3b470a713ca80bed |

| Build | Label | Instructions including entry | Stack | cmp/test | Conditional jumps | Calls | Returns |
|---|---|---:|---:|---:|---:|---:|---:|
| develop | null | 589 | 129 | 68 | 84 | 4 | 2 |
| develop | text | 1037 | 209 | 100 | 116 | 84 | 2 |
| trial | null | 509 | 49 | 68 | 84 | 4 | 2 |
| trial | text | 909 | 81 | 100 | 116 | 84 | 2 |

### ID 55 series 1 (quiet)

2026-12-29T16:27:07Z to 2026-12-29T16:29:03Z, cpu3 100.00% busy, cpu7 2.39% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.23 | 4.61 | -43.41 [-44.42, -41.92] | -43.48 | -43.41 | 16 | 6.90 | -43.41 | 0.01 | yes |
| legacy → trial | get | null | 8.23 | 4.17 | -48.89 [-49.44, -47.43] | -49.07 | -48.88 | 16 | 11.80 | -48.89 | 0.01 | yes |
| develop → trial | get | null | 4.61 | 4.17 | -9.58 [-10.30, -8.89] | -10.02 | -9.31 | 15 | 9.65 | -9.58 | 0.01 | no |
| legacy → develop | get | text | 25.07 | 22.47 | -9.43 [-10.80, -8.52] | -9.87 | -9.43 | 16 | 3.37 | -9.45 | 0.02 | yes |
| legacy → trial | get | text | 25.07 | 22.23 | -10.62 [-11.82, -8.53] | -10.62 | -10.74 | 15 | 7.54 | -10.97 | 0.01 | yes |
| develop → trial | get | text | 22.47 | 22.23 | -1.10 [-2.47, +0.12] | -1.64 | -0.86 | 12 | 7.54 | -1.16 | 0.02 | no |
| legacy → develop | get_conditional | null | 7.63 | 3.02 | -60.17 [-61.13, -58.17] | -59.38 | -60.63 | 16 | 13.65 | -60.17 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.63 | 2.56 | -66.37 [-67.22, -65.72] | -66.32 | -66.69 | 16 | 10.40 | -66.46 | 0.01 | yes |
| develop → trial | get_conditional | null | 3.02 | 2.56 | -15.58 [-17.53, -13.56] | -13.95 | -15.75 | 16 | 25.31 | -15.79 | 0.02 | no |
| legacy → develop | get_conditional | text | 25.28 | 22.53 | -10.65 [-12.45, -9.56] | -10.40 | -10.66 | 16 | 7.97 | -10.65 | 0.02 | yes |
| legacy → trial | get_conditional | text | 25.28 | 21.71 | -13.93 [-16.70, -12.65] | -14.29 | -12.75 | 16 | 7.18 | -13.93 | 0.01 | yes |
| develop → trial | get_conditional | text | 22.53 | 21.71 | -3.93 [-4.95, -2.63] | -4.55 | -3.04 | 15 | 5.17 | -3.46 | 0.02 | no |

### ID 55 series 2 (quiet)

2026-12-29T16:31:18Z to 2026-12-29T16:33:14Z, cpu3 100.00% busy, cpu7 8.51% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.24 | 4.73 | -42.83 [-43.55, -40.68] | -42.84 | -42.32 | 16 | 16.17 | -42.83 | 0.03 | yes |
| legacy → trial | get | null | 8.24 | 4.29 | -47.80 [-49.12, -46.14] | -48.25 | -47.40 | 16 | 16.17 | -47.80 | 0.02 | yes |
| develop → trial | get | null | 4.73 | 4.29 | -9.46 [-10.37, -4.35] | -9.54 | -9.46 | 13 | 27.64 | -9.44 | 0.03 | no |
| legacy → develop | get | text | 25.81 | 23.21 | -10.02 [-11.06, -7.08] | -9.75 | -10.05 | 15 | 14.15 | -10.02 | 0.01 | no |
| legacy → trial | get | text | 25.81 | 22.40 | -12.25 [-13.57, -10.82] | -12.25 | -12.20 | 16 | 12.21 | -12.25 | 0.02 | yes |
| develop → trial | get | text | 23.21 | 22.40 | -2.89 [-5.50, -1.79] | -2.43 | -3.10 | 15 | 12.21 | -2.89 | 0.02 | no |
| legacy → develop | get_conditional | null | 7.76 | 3.07 | -60.41 [-61.34, -59.28] | -60.60 | -60.09 | 16 | 12.98 | -60.42 | 0.03 | yes |
| legacy → trial | get_conditional | null | 7.76 | 2.63 | -65.49 [-66.41, -61.87] | -65.49 | -65.48 | 16 | 21.47 | -65.49 | 0.03 | yes |
| develop → trial | get_conditional | null | 3.07 | 2.63 | -13.47 [-15.28, -10.09] | -12.89 | -15.18 | 15 | 25.54 | -13.46 | 0.03 | no |
| legacy → develop | get_conditional | text | 25.31 | 22.85 | -10.26 [-10.92, -8.66] | -9.85 | -10.26 | 14 | 22.08 | -10.27 | 0.02 | no |
| legacy → trial | get_conditional | text | 25.31 | 21.95 | -13.44 [-14.61, -11.88] | -13.96 | -13.01 | 15 | 21.96 | -13.44 | 0.03 | no |
| develop → trial | get_conditional | text | 22.85 | 21.95 | -3.57 [-5.26, -3.23] | -4.69 | -3.44 | 14 | 20.21 | -3.57 | 0.02 | no |

### ID 7 series 1 (quiet)

2026-12-29T16:34:32Z to 2026-12-29T16:35:33Z, cpu3 100.00% busy, cpu7 1.37% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.37 | 2.93 | -60.22 [-61.21, -59.96] | -59.89 | -60.79 | 16 | 10.18 | -60.22 | 0.02 | yes |
| legacy → trial | get | null | 7.37 | 2.55 | -65.12 [-65.42, -63.41] | -65.12 | -64.70 | 16 | 32.43 | -65.11 | 0.01 | yes |
| develop → trial | get | null | 2.93 | 2.55 | -10.16 [-13.55, -7.74] | -11.67 | -9.11 | 13 | 33.78 | -10.16 | 0.03 | no |
| legacy → develop | get | text | 24.72 | 22.43 | -9.46 [-10.28, -9.05] | -9.52 | -9.39 | 16 | 7.25 | -9.26 | 0.02 | yes |
| legacy → trial | get | text | 24.72 | 21.90 | -11.39 [-12.53, -10.57] | -11.33 | -11.51 | 16 | 10.28 | -11.30 | 0.01 | yes |
| develop → trial | get | text | 22.43 | 21.90 | -1.87 [-2.78, +0.70] | -1.86 | -2.21 | 11 | 7.94 | -1.85 | 0.02 | no |

### ID 7 series 2 (quiet)

2026-12-29T16:36:51Z to 2026-12-29T16:37:52Z, cpu3 100.00% busy, cpu7 1.67% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.34 | 2.93 | -60.00 [-60.29, -59.19] | -59.59 | -60.07 | 16 | 2.37 | -60.00 | 0.02 | yes |
| legacy → trial | get | null | 7.34 | 2.55 | -65.39 [-65.58, -64.88] | -65.51 | -65.34 | 16 | 3.48 | -65.39 | 0.02 | yes |
| develop → trial | get | null | 2.93 | 2.55 | -12.93 [-13.80, -12.15] | -13.22 | -12.82 | 16 | 9.85 | -12.92 | 0.02 | yes |
| legacy → develop | get | text | 24.68 | 22.34 | -9.14 [-9.63, -8.41] | -9.38 | -8.75 | 16 | 2.45 | -9.13 | 0.02 | yes |
| legacy → trial | get | text | 24.68 | 21.82 | -11.59 [-11.88, -10.84] | -11.61 | -11.27 | 16 | 3.27 | -11.64 | 0.02 | yes |
| develop → trial | get | text | 22.34 | 21.82 | -2.33 [-2.98, -1.92] | -2.26 | -2.33 | 15 | 4.34 | -2.44 | 0.02 | no |

## Read decisions

| Bytes | ID | Loop | Label | Pair | First | Second | Result |
|---:|---:|---|---|---|---|---|---|
| 106 | 55 | get | null | legacy → develop | gain | gain | gain |
| 106 | 55 | get | null | legacy → trial | gain | gain | gain |
| 106 | 55 | get | null | develop → trial | inconclusive | gain | inconclusive |
| 106 | 55 | get | text | legacy → develop | gain | gain | gain |
| 106 | 55 | get | text | legacy → trial | gain | gain | gain |
| 106 | 55 | get | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 106 | 55 | get_conditional | null | legacy → develop | gain | gain | gain |
| 106 | 55 | get_conditional | null | legacy → trial | gain | gain | gain |
| 106 | 55 | get_conditional | null | develop → trial | inconclusive | gain | inconclusive |
| 106 | 55 | get_conditional | text | legacy → develop | gain | gain | gain |
| 106 | 55 | get_conditional | text | legacy → trial | gain | gain | gain |
| 106 | 55 | get_conditional | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 106 | 7 | get | null | legacy → develop | gain | gain | gain |
| 106 | 7 | get | null | legacy → trial | gain | gain | gain |
| 106 | 7 | get | null | develop → trial | inconclusive | inconclusive | inconclusive |
| 106 | 7 | get | text | legacy → develop | gain | gain | gain |
| 106 | 7 | get | text | legacy → trial | inconclusive | gain | inconclusive |
| 106 | 7 | get | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | 55 | get | null | legacy → develop | gain | gain | gain |
| 119 | 55 | get | null | legacy → trial | gain | gain | gain |
| 119 | 55 | get | null | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | 55 | get | text | legacy → develop | gain | inconclusive | inconclusive |
| 119 | 55 | get | text | legacy → trial | gain | gain | gain |
| 119 | 55 | get | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | 55 | get_conditional | null | legacy → develop | gain | gain | gain |
| 119 | 55 | get_conditional | null | legacy → trial | gain | gain | gain |
| 119 | 55 | get_conditional | null | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | 55 | get_conditional | text | legacy → develop | gain | inconclusive | inconclusive |
| 119 | 55 | get_conditional | text | legacy → trial | gain | inconclusive | inconclusive |
| 119 | 55 | get_conditional | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | 7 | get | null | legacy → develop | gain | gain | gain |
| 119 | 7 | get | null | legacy → trial | gain | gain | gain |
| 119 | 7 | get | null | develop → trial | inconclusive | gain | inconclusive |
| 119 | 7 | get | text | legacy → develop | gain | gain | gain |
| 119 | 7 | get | text | legacy → trial | gain | gain | gain |
| 119 | 7 | get | text | develop → trial | inconclusive | inconclusive | inconclusive |

## Write timings

### 106 heap series 1 (quiet)

2026-12-29T16:37:57Z to 2026-12-29T16:38:58Z, cpu3 100.00% busy, cpu7 1.00% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.41 | 51.14 | +5.74 [+3.98, +6.35] | +5.69 | +5.74 | 15 | 6.14 | +5.74 | 0.02 | no |
| legacy → trial | put_slice | null | 48.41 | 36.29 | -25.22 [-26.45, -24.93] | -25.24 | -25.22 | 16 | 3.45 | -25.22 | 0.02 | yes |
| develop → trial | put_slice | null | 51.14 | 36.29 | -29.10 [-29.75, -28.98] | -29.08 | -29.10 | 16 | 3.28 | -29.11 | 0.02 | yes |
| legacy → develop | put_slice | text | 719.85 | 725.38 | +0.48 [-1.62, +1.35] | -0.74 | +0.97 | 9 | 9.08 | +0.82 | 0.02 | no |
| legacy → trial | put_slice | text | 719.85 | 711.25 | -1.63 [-2.40, -0.99] | -2.13 | -1.14 | 14 | 9.21 | -1.44 | 0.02 | no |
| develop → trial | put_slice | text | 725.38 | 711.25 | -1.79 [-2.48, -1.29] | -1.86 | -1.70 | 14 | 2.56 | -1.81 | 0.02 | no |

### 106 heap series 2 (quiet)

2026-12-29T16:42:30Z to 2026-12-29T16:43:31Z, cpu3 100.00% busy, cpu7 0.88% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.40 | 51.22 | +6.00 [+5.69, +6.52] | +6.00 | +6.03 | 15 | 2.69 | +6.00 | 0.02 | yes |
| legacy → trial | put_slice | null | 48.40 | 36.45 | -24.59 [-25.17, -21.61] | -22.74 | -24.86 | 16 | 8.43 | -24.64 | 0.02 | yes |
| develop → trial | put_slice | null | 51.22 | 36.45 | -28.69 [-29.13, -26.12] | -27.26 | -29.07 | 16 | 7.86 | -28.86 | 0.02 | yes |
| legacy → develop | put_slice | text | 718.13 | 723.94 | +0.46 [-2.39, +1.21] | +0.97 | -1.34 | 9 | 7.40 | +0.45 | 0.02 | no |
| legacy → trial | put_slice | text | 718.13 | 713.46 | -1.37 [-2.52, +0.05] | -1.17 | -1.86 | 11 | 7.40 | -1.37 | 0.01 | no |
| develop → trial | put_slice | text | 723.94 | 713.46 | -1.19 [-2.17, -0.47] | -1.81 | -0.80 | 13 | 3.22 | -1.20 | 0.02 | no |

### 106 control series 1 (quiet)

2026-12-29T16:39:03Z to 2026-12-29T16:40:04Z, cpu3 100.00% busy, cpu7 4.09% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.50 | 51.58 | +7.02 [+6.63, +7.28] | +7.06 | +6.90 | 16 | 0.66 | +7.02 | 0.02 | yes |
| legacy → trial | put_slice | null | 48.50 | 36.46 | -25.08 [-25.47, -24.49] | -25.25 | -24.77 | 16 | 2.39 | -25.08 | 0.02 | yes |
| develop → trial | put_slice | null | 51.58 | 36.46 | -30.00 [-30.11, -29.47] | -30.03 | -29.79 | 16 | 2.39 | -30.00 | 0.02 | yes |
| legacy → develop | put_slice | text | 733.27 | 734.24 | +0.85 [+0.01, +1.42] | +1.21 | +0.12 | 12 | 2.65 | +0.85 | 0.02 | no |
| legacy → trial | put_slice | text | 733.27 | 718.37 | -1.72 [-2.66, -1.28] | -1.60 | -2.21 | 16 | 2.40 | -1.71 | 0.02 | no |
| develop → trial | put_slice | text | 734.24 | 718.37 | -2.62 [-2.79, -2.42] | -2.62 | -2.62 | 16 | 1.59 | -2.62 | 0.02 | yes |

### 106 control series 2 (quiet)

2026-12-29T16:44:11Z to 2026-12-29T16:45:10Z, cpu3 100.00% busy, cpu7 2.35% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.29 | 51.62 | +6.43 [+5.60, +7.86] | +5.85 | +7.45 | 15 | 7.68 | +6.43 | 0.02 | no |
| legacy → trial | put_slice | null | 48.29 | 36.33 | -25.50 [-25.94, -24.16] | -25.56 | -24.95 | 16 | 3.59 | -25.50 | 0.02 | yes |
| develop → trial | put_slice | null | 51.62 | 36.33 | -30.82 [-31.56, -29.36] | -30.19 | -31.22 | 16 | 7.65 | -30.83 | 0.01 | yes |
| legacy → develop | put_slice | text | 718.25 | 719.20 | +0.58 [-0.56, +1.73] | +0.60 | +0.58 | 10 | 6.31 | +0.68 | 0.03 | no |
| legacy → trial | put_slice | text | 718.25 | 700.86 | -1.69 [-2.50, -1.00] | -1.94 | -1.41 | 13 | 6.96 | -1.68 | 0.01 | no |
| develop → trial | put_slice | text | 719.20 | 700.86 | -2.70 [-3.04, -1.49] | -2.77 | -2.12 | 14 | 7.26 | -2.70 | 0.01 | no |

### 119 heap series 1 (quiet)

2026-12-29T16:40:09Z to 2026-12-29T16:41:12Z, cpu3 100.00% busy, cpu7 1.97% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.57 | 42.07 | -17.14 [-17.98, -15.59] | -16.57 | -17.26 | 15 | 5.73 | -17.13 | 0.03 | yes |
| legacy → trial | put_slice | null | 50.57 | 37.60 | -25.12 [-26.05, -23.27] | -25.85 | -24.91 | 15 | 8.85 | -25.14 | 0.02 | yes |
| develop → trial | put_slice | null | 42.07 | 37.60 | -9.72 [-11.23, -9.21] | -10.04 | -9.69 | 15 | 8.38 | -9.72 | 0.03 | yes |
| legacy → develop | put_slice | text | 733.14 | 728.01 | -0.09 [-1.12, +0.52] | -0.30 | +0.25 | 11 | 4.99 | -0.09 | 0.03 | no |
| legacy → trial | put_slice | text | 733.14 | 707.31 | -3.50 [-3.69, -3.23] | -3.24 | -3.64 | 16 | 4.95 | -3.50 | 0.01 | no |
| develop → trial | put_slice | text | 728.01 | 707.31 | -3.08 [-3.90, -2.27] | -2.78 | -4.07 | 14 | 5.86 | -3.07 | 0.03 | no |

### 119 heap series 2 (busy sibling, excluded)

2026-12-29T16:45:15Z to 2026-12-29T16:46:17Z, cpu3 100.00% busy, cpu7 30.72% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 52.47 | 44.52 | -12.54 [-16.58, +0.86] | -7.56 | -15.54 | 11 | 38.72 | -14.23 | 0.02 | no |
| legacy → trial | put_slice | null | 52.47 | 39.27 | -25.47 [-26.27, -22.96] | -25.02 | -25.47 | 16 | 36.66 | -25.47 | 0.01 | no |
| develop → trial | put_slice | null | 44.52 | 39.27 | -13.08 [-24.00, -10.01] | -17.58 | -9.75 | 15 | 45.25 | -13.08 | 0.02 | no |
| legacy → develop | put_slice | text | 782.88 | 795.36 | -0.64 [-2.27, +5.35] | -0.84 | +0.98 | 9 | 70.67 | -0.65 | 0.02 | no |
| legacy → trial | put_slice | text | 782.88 | 760.85 | -2.34 [-4.59, +4.44] | -2.97 | -1.07 | 10 | 65.68 | -2.34 | 0.01 | no |
| develop → trial | put_slice | text | 795.36 | 760.85 | -2.21 [-8.24, +0.51] | -1.05 | -2.25 | 11 | 44.91 | -2.20 | 0.02 | no |

### 119 heap series 3 (quiet)

2026-12-29T16:52:42Z to 2026-12-29T16:53:45Z, cpu3 100.00% busy, cpu7 4.85% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.85 | 42.25 | -17.09 [-17.86, -15.15] | -17.00 | -17.29 | 15 | 10.10 | -17.10 | 0.02 | yes |
| legacy → trial | put_slice | null | 50.85 | 38.19 | -24.81 [-26.02, -23.62] | -25.44 | -24.15 | 16 | 8.08 | -24.81 | 0.01 | yes |
| develop → trial | put_slice | null | 42.25 | 38.19 | -9.36 [-10.96, -7.48] | -10.15 | -8.30 | 16 | 8.96 | -9.32 | 0.03 | yes |
| legacy → develop | put_slice | text | 745.36 | 740.71 | -0.79 [-3.11, +0.20] | -0.46 | -1.21 | 12 | 12.28 | -0.72 | 0.02 | no |
| legacy → trial | put_slice | text | 745.36 | 727.08 | -2.67 [-4.32, -0.30] | -2.31 | -3.49 | 12 | 16.13 | -2.68 | 0.03 | no |
| develop → trial | put_slice | text | 740.71 | 727.08 | -2.38 [-3.35, +1.02] | -1.53 | -2.75 | 11 | 11.55 | -2.38 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-29T16:41:17Z to 2026-12-29T16:42:20Z, cpu3 100.00% busy, cpu7 5.33% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.12 | 42.56 | -17.50 [-18.10, -15.97] | -17.82 | -16.57 | 16 | 24.71 | -17.49 | 0.03 | no |
| legacy → trial | put_slice | null | 51.12 | 37.92 | -25.92 [-26.45, -25.56] | -26.05 | -25.56 | 16 | 16.79 | -25.92 | 0.02 | yes |
| develop → trial | put_slice | null | 42.56 | 37.92 | -10.68 [-12.00, -9.59] | -10.68 | -10.50 | 16 | 7.78 | -10.68 | 0.01 | yes |
| legacy → develop | put_slice | text | 729.44 | 722.92 | -1.32 [-3.14, +0.10] | -1.10 | -1.32 | 11 | 8.00 | -1.32 | 0.02 | no |
| legacy → trial | put_slice | text | 729.44 | 708.95 | -2.55 [-4.70, -1.58] | -2.23 | -3.60 | 13 | 9.13 | -2.55 | 0.02 | no |
| develop → trial | put_slice | text | 722.92 | 708.95 | -2.06 [-3.73, +0.63] | -2.06 | -2.57 | 10 | 9.03 | -2.06 | 0.02 | no |

### 119 control series 2 (quiet)

2026-12-29T16:53:50Z to 2026-12-29T16:54:54Z, cpu3 100.00% busy, cpu7 4.39% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.98 | 41.89 | -17.12 [-18.02, -15.36] | -17.30 | -16.37 | 16 | 9.31 | -17.12 | 0.00 | yes |
| legacy → trial | put_slice | null | 50.98 | 38.22 | -25.15 [-25.55, -24.67] | -25.31 | -25.00 | 16 | 8.06 | -25.15 | 0.00 | yes |
| develop → trial | put_slice | null | 41.89 | 38.22 | -9.24 [-11.27, -8.54] | -9.24 | -9.49 | 16 | 8.07 | -9.24 | 0.00 | yes |
| legacy → develop | put_slice | text | 731.48 | 724.35 | -0.75 [-1.39, +0.77] | -0.91 | +0.36 | 11 | 8.58 | -0.75 | 0.00 | no |
| legacy → trial | put_slice | text | 731.48 | 712.61 | -2.64 [-3.25, -1.23] | -2.56 | -2.64 | 13 | 10.58 | -2.63 | 0.00 | no |
| develop → trial | put_slice | text | 724.35 | 712.61 | -1.90 [-4.78, -1.25] | -1.56 | -3.69 | 14 | 8.87 | -1.90 | 0.00 | no |

## Both quiet series

| Bytes | Caller | Label | Pair | First | Second | Result |
|---:|---|---|---|---|---|---|
| 106 | heap | null | legacy → develop | inconclusive | loss | inconclusive |
| 106 | heap | null | legacy → trial | gain | gain | gain |
| 106 | heap | null | develop → trial | gain | gain | gain |
| 106 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 106 | control | null | legacy → develop | loss | inconclusive | inconclusive |
| 106 | control | null | legacy → trial | gain | gain | gain |
| 106 | control | null | develop → trial | gain | gain | gain |
| 106 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | control | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 106 | control | text | develop → trial | gain | inconclusive | inconclusive |
| 119 | heap | null | legacy → develop | gain | gain | gain |
| 119 | heap | null | legacy → trial | gain | gain | gain |
| 119 | heap | null | develop → trial | gain | gain | gain |
| 119 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | control | null | legacy → develop | inconclusive | gain | inconclusive |
| 119 | control | null | legacy → trial | gain | gain | gain |
| 119 | control | null | develop → trial | gain | gain | gain |
| 119 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | control | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 119 | control | text | develop → trial | inconclusive | inconclusive | inconclusive |

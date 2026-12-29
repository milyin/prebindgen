# Second write of 16 rows, including old-owner cleanup

| Bytes | Build | Labels | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |
|---:|---|---|---:|---:|---:|---:|---:|---:|
| 106 | develop | null | 575 | 123 | 68 | 84 | 3 | 1 |
| 106 | develop | text | 1023 | 203 | 100 | 116 | 83 | 1 |
| 106 | first | null | 500 | 71 | 54 | 70 | 5 | 3 |
| 106 | first | text | 900 | 103 | 86 | 102 | 85 | 3 |
| 119 | develop | null | 575 | 123 | 68 | 84 | 3 | 1 |
| 119 | develop | text | 1023 | 203 | 100 | 116 | 83 | 1 |
| 119 | first | null | 500 | 71 | 54 | 70 | 5 | 3 |
| 119 | first | text | 900 | 103 | 86 | 102 | 85 | 3 |

## Paired writes

Positive means slower on the right. Clears applies to one series.

### 106 source bytes

| Build | Heap call | Control call | Entry | Writer | from_iter | fold |
|---|---|---|---|---|---|---|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 | — | — |
| develop | 0x154d | 0x2231 | 0x74770 | 0x8a730 | — | — |
| first | 0x154d | 0x2231 | 0x74800 | 0x8be50 | 0x85820 | 0x8d740 |

### 106 heap series 1 (busy sibling, excluded)

2026-12-29T09:34:05Z to 2026-12-29T09:35:05Z, cpu3 100.00% busy, cpu7 16.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.92 | 51.48 | +5.06 [+4.48, +16.42] | +5.43 | +4.57 | 15 | 13.46 | +5.07 | 0.01 | no |
| legacy → first | put_slice | null | 48.92 | 40.51 | -18.00 [-18.44, -15.87] | -18.00 | -17.70 | 15 | 21.37 | -18.00 | 0.01 | no |
| develop → first | put_slice | null | 51.48 | 40.51 | -21.67 [-22.74, -20.62] | -22.25 | -20.91 | 16 | 25.05 | -21.67 | 0.02 | no |
| legacy → develop | put_slice | text | 726.16 | 736.39 | +1.08 [-0.54, +6.49] | +2.63 | +0.23 | 11 | 38.03 | +0.74 | 0.02 | no |
| legacy → first | put_slice | text | 726.16 | 721.63 | +0.03 [-1.33, +2.42] | -0.24 | +0.61 | 8 | 35.44 | +0.04 | 0.02 | no |
| develop → first | put_slice | text | 736.39 | 721.63 | -1.02 [-8.32, +1.52] | -1.36 | -0.49 | 10 | 42.34 | -0.79 | 0.02 | no |

### 106 heap series 2 (quiet)

2026-12-29T09:36:30Z to 2026-12-29T09:37:32Z, cpu3 100.00% busy, cpu7 2.25% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.40 | 51.13 | +5.71 [+5.24, +6.02] | +5.75 | +5.41 | 16 | 2.56 | +5.68 | 0.01 | yes |
| legacy → first | put_slice | null | 48.40 | 39.73 | -17.96 [-18.42, -17.47] | -17.72 | -18.26 | 16 | 1.83 | -17.96 | 0.01 | yes |
| develop → first | put_slice | null | 51.13 | 39.73 | -22.25 [-22.53, -21.95] | -22.15 | -22.30 | 16 | 1.84 | -22.25 | 0.01 | yes |
| legacy → develop | put_slice | text | 718.21 | 726.43 | +0.50 [-5.04, +2.04] | +0.10 | +0.72 | 9 | 25.89 | +0.92 | 0.04 | no |
| legacy → first | put_slice | text | 718.21 | 713.24 | -1.64 [-6.69, -0.49] | -2.09 | -1.16 | 15 | 11.99 | -1.29 | 0.03 | no |
| develop → first | put_slice | text | 726.43 | 713.24 | -2.38 [-4.22, -1.04] | -1.94 | -2.85 | 16 | 4.92 | -2.38 | 0.03 | no |

### 106 heap series 3 (quiet)

2026-12-29T09:49:23Z to 2026-12-29T09:50:22Z, cpu3 100.00% busy, cpu7 2.55% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.92 | 52.48 | +4.90 [+4.14, +6.15] | +4.93 | +4.90 | 14 | 7.97 | +4.91 | 0.01 | no |
| legacy → first | put_slice | null | 49.92 | 41.00 | -17.36 [-18.43, -12.76] | -17.36 | -17.71 | 16 | 14.21 | -17.36 | 0.01 | yes |
| develop → first | put_slice | null | 52.48 | 41.00 | -21.51 [-22.15, -18.73] | -21.03 | -21.82 | 16 | 14.21 | -21.51 | 0.01 | yes |
| legacy → develop | put_slice | text | 744.10 | 747.96 | +1.15 [-0.10, +2.91] | +0.72 | +1.31 | 12 | 5.73 | +1.15 | 0.00 | no |
| legacy → first | put_slice | text | 744.10 | 738.57 | -0.73 [-1.40, +0.94] | +0.11 | -0.79 | 10 | 5.30 | -0.73 | 0.00 | no |
| develop → first | put_slice | text | 747.96 | 738.57 | -1.84 [-2.49, -0.29] | -1.60 | -1.85 | 12 | 7.28 | -1.84 | 0.00 | no |

### 106 control series 1 (busy sibling, excluded)

2026-12-29T09:37:57Z to 2026-12-29T09:38:58Z, cpu3 100.00% busy, cpu7 45.54% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.24 | 55.40 | +7.23 [+6.54, +11.10] | +7.53 | +7.07 | 15 | 42.58 | +7.22 | 28.57 | no |
| legacy → first | put_slice | null | 49.24 | 43.82 | -16.51 [-20.14, -12.65] | -16.51 | -16.54 | 15 | 32.36 | -17.83 | 28.44 | no |
| develop → first | put_slice | null | 55.40 | 43.82 | -22.22 [-28.33, -19.29] | -22.22 | -21.56 | 15 | 48.21 | -23.06 | 38.40 | no |
| legacy → develop | put_slice | text | 777.62 | 804.95 | +0.96 [-2.60, +5.21] | +1.36 | +0.74 | 11 | 48.85 | +0.44 | 35.22 | no |
| legacy → first | put_slice | text | 777.62 | 1095.66 | -0.75 [-4.29, +13.21] | -0.64 | -0.84 | 8 | 40.67 | +0.93 | 30.58 | no |
| develop → first | put_slice | text | 804.95 | 1095.66 | +0.18 [-1.74, +5.15] | +1.91 | -0.73 | 9 | 43.74 | +0.76 | 35.67 | no |

### 106 control series 2 (busy sibling, excluded)

2026-12-29T09:41:33Z to 2026-12-29T09:42:33Z, cpu3 100.00% busy, cpu7 26.16% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.65 | 53.15 | +6.94 [+6.07, +9.33] | +6.94 | +6.97 | 15 | 27.30 | +7.52 | 21.67 | no |
| legacy → first | put_slice | null | 49.65 | 41.94 | -16.40 [-17.56, -14.63] | -15.92 | -16.49 | 15 | 37.13 | -16.50 | 23.01 | no |
| develop → first | put_slice | null | 53.15 | 41.94 | -22.05 [-22.49, -19.98] | -22.15 | -20.81 | 15 | 34.80 | -22.20 | 22.68 | no |
| legacy → develop | put_slice | text | 735.10 | 738.59 | -0.30 [-4.44, +2.93] | -0.49 | +0.97 | 9 | 30.65 | -0.30 | 0.02 | no |
| legacy → first | put_slice | text | 735.10 | 732.05 | -0.76 [-2.55, +0.46] | -1.68 | -0.18 | 11 | 14.89 | -0.76 | 0.02 | no |
| develop → first | put_slice | text | 738.59 | 732.05 | +0.05 [-2.13, +10.82] | +0.05 | +1.77 | 8 | 54.95 | +0.05 | 0.02 | no |

### 106 control series 3 (busy sibling, excluded)

2026-12-29T09:44:48Z to 2026-12-29T09:45:47Z, cpu3 100.00% busy, cpu7 24.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.11 | 52.97 | +7.30 [+6.32, +15.41] | +6.67 | +8.13 | 15 | 23.31 | +7.30 | 0.16 | no |
| legacy → first | put_slice | null | 49.11 | 41.25 | -17.44 [-17.99, -12.58] | -15.14 | -17.44 | 16 | 20.48 | -17.30 | 0.20 | no |
| develop → first | put_slice | null | 52.97 | 41.25 | -23.56 [-29.20, -22.59] | -26.08 | -23.56 | 16 | 16.91 | -23.56 | 0.41 | yes |
| legacy → develop | put_slice | text | 740.26 | 743.78 | +0.28 [-2.11, +1.95] | +1.92 | -0.31 | 8 | 23.07 | +0.28 | 0.61 | no |
| legacy → first | put_slice | text | 740.26 | 736.75 | -0.25 [-1.82, +4.42] | +1.07 | -0.29 | 10 | 22.96 | -0.29 | 0.17 | no |
| develop → first | put_slice | text | 743.78 | 736.75 | -1.54 [-2.91, +0.09] | -2.95 | -1.46 | 12 | 20.75 | -1.47 | 0.89 | no |

### 106 control series 4 (quiet)

2026-12-29T09:45:52Z to 2026-12-29T09:46:50Z, cpu3 100.00% busy, cpu7 8.91% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.41 | 53.03 | +7.81 [+6.72, +13.06] | +7.42 | +9.09 | 14 | 20.91 | +7.82 | 0.00 | no |
| legacy → first | put_slice | null | 49.41 | 41.16 | -17.22 [-17.95, -11.60] | -17.27 | -17.22 | 13 | 28.82 | -17.22 | 0.00 | no |
| develop → first | put_slice | null | 53.03 | 41.16 | -23.19 [-24.31, -17.32] | -23.05 | -23.19 | 16 | 30.21 | -23.20 | 0.00 | no |
| legacy → develop | put_slice | text | 741.12 | 742.56 | +0.65 [-1.43, +2.02] | -0.02 | +2.14 | 9 | 18.69 | +0.65 | 0.00 | no |
| legacy → first | put_slice | text | 741.12 | 744.71 | +0.53 [-1.54, +3.56] | +0.53 | +0.03 | 9 | 9.22 | +0.53 | 0.00 | no |
| develop → first | put_slice | text | 742.56 | 744.71 | -0.22 [-0.85, +1.41] | +0.52 | -0.67 | 9 | 22.82 | -0.49 | 0.00 | no |

### 106 control series 5 (busy sibling, excluded)

2026-12-29T09:50:27Z to 2026-12-29T09:51:26Z, cpu3 100.00% busy, cpu7 12.09% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.11 | 53.59 | +7.40 [+5.30, +11.16] | +9.15 | +7.17 | 14 | 27.27 | +7.40 | 0.00 | no |
| legacy → first | put_slice | null | 50.11 | 42.17 | -14.36 [-16.60, -13.21] | -14.63 | -13.87 | 15 | 30.59 | -14.36 | 0.00 | no |
| develop → first | put_slice | null | 53.59 | 42.17 | -20.24 [-22.50, -18.02] | -21.98 | -17.93 | 15 | 27.41 | -20.24 | 0.00 | no |
| legacy → develop | put_slice | text | 752.62 | 759.21 | +1.41 [-0.63, +3.97] | +1.72 | -0.33 | 10 | 22.12 | +1.41 | 0.00 | no |
| legacy → first | put_slice | text | 752.62 | 751.37 | -0.39 [-3.78, +4.07] | -0.89 | -0.39 | 8 | 13.18 | -0.39 | 0.00 | no |
| develop → first | put_slice | text | 759.21 | 751.37 | -0.67 [-4.73, +2.73] | +0.56 | -1.03 | 9 | 15.30 | -0.68 | 0.00 | no |

### 106 control series 6 (quiet)

2026-12-29T09:51:31Z to 2026-12-29T09:52:31Z, cpu3 100.00% busy, cpu7 7.35% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.22 | 51.85 | +6.97 [+6.56, +9.31] | +7.29 | +6.97 | 16 | 6.41 | +6.95 | 0.02 | yes |
| legacy → first | put_slice | null | 48.22 | 40.13 | -16.62 [-17.51, -14.64] | -16.90 | -15.85 | 16 | 20.24 | -16.91 | 0.02 | no |
| develop → first | put_slice | null | 51.85 | 40.13 | -22.67 [-23.38, -21.05] | -23.16 | -21.55 | 16 | 9.92 | -23.02 | 0.03 | yes |
| legacy → develop | put_slice | text | 722.18 | 725.35 | +0.96 [-6.26, +1.67] | +1.10 | -3.82 | 9 | 38.06 | +0.95 | 0.03 | no |
| legacy → first | put_slice | text | 722.18 | 716.88 | -0.18 [-10.04, +1.06] | +0.70 | -10.14 | 9 | 29.15 | -0.18 | 0.03 | no |
| develop → first | put_slice | text | 725.35 | 716.88 | -0.91 [-1.22, +0.37] | -0.39 | -1.29 | 12 | 32.68 | -0.77 | 0.03 | no |

### 119 source bytes

| Build | Heap call | Control call | Entry | Writer | from_iter | fold |
|---|---|---|---|---|---|---|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 | — | — |
| develop | 0x154d | 0x2231 | 0x747c0 | 0x8a780 | — | — |
| first | 0x154d | 0x2231 | 0x74850 | 0x8bea0 | 0x85870 | 0x8d790 |

### 119 heap series 1 (quiet)

2026-12-29T09:47:06Z to 2026-12-29T09:48:10Z, cpu3 100.00% busy, cpu7 5.54% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.56 | 43.28 | -15.61 [-17.21, -14.09] | -16.39 | -15.28 | 16 | 8.60 | -15.61 | 0.00 | yes |
| legacy → first | put_slice | null | 51.56 | 47.36 | -8.40 [-9.73, -7.39] | -7.79 | -9.20 | 15 | 7.11 | -8.40 | 0.00 | yes |
| develop → first | put_slice | null | 43.28 | 47.36 | +9.60 [+6.84, +11.57] | +11.75 | +7.10 | 16 | 8.60 | +9.60 | -0.00 | yes |
| legacy → develop | put_slice | text | 759.11 | 760.91 | +0.57 [-5.29, +5.04] | -2.27 | +1.68 | 9 | 15.85 | +0.57 | 0.00 | no |
| legacy → first | put_slice | text | 759.11 | 751.86 | -1.71 [-6.20, +0.55] | -4.27 | +0.11 | 9 | 14.27 | -1.71 | 0.00 | no |
| develop → first | put_slice | text | 760.91 | 751.86 | -1.15 [-3.29, -0.24] | -1.22 | -1.15 | 12 | 18.96 | -1.29 | 0.00 | no |

### 119 heap series 2 (quiet)

2026-12-29T09:52:42Z to 2026-12-29T09:53:48Z, cpu3 100.00% busy, cpu7 3.14% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.82 | 41.99 | -17.64 [-23.01, -16.73] | -17.21 | -17.69 | 16 | 19.09 | -17.64 | 0.01 | no |
| legacy → first | put_slice | null | 50.82 | 45.96 | -9.60 [-13.93, -8.97] | -9.86 | -9.60 | 15 | 20.53 | -9.60 | 0.01 | no |
| develop → first | put_slice | null | 41.99 | 45.96 | +9.67 [+6.46, +11.09] | +8.47 | +10.10 | 15 | 9.97 | +9.69 | 0.02 | no |
| legacy → develop | put_slice | text | 736.11 | 727.82 | -1.14 [-1.88, +0.11] | -1.35 | -1.01 | 12 | 8.51 | -0.98 | 0.02 | no |
| legacy → first | put_slice | text | 736.11 | 735.92 | +0.04 [-0.81, +1.88] | -0.23 | +0.66 | 8 | 9.28 | +0.05 | 0.01 | no |
| develop → first | put_slice | text | 727.82 | 735.92 | +0.72 [+0.35, +2.04] | +0.78 | +0.72 | 13 | 10.45 | +0.73 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-29T09:48:15Z to 2026-12-29T09:49:18Z, cpu3 100.00% busy, cpu7 3.97% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.24 | 42.66 | -16.67 [-18.32, -15.23] | -16.67 | -16.19 | 16 | 5.54 | -16.90 | 0.01 | yes |
| legacy → first | put_slice | null | 51.24 | 46.41 | -9.69 [-10.67, -8.62] | -9.71 | -9.69 | 16 | 4.49 | -9.68 | 0.01 | yes |
| develop → first | put_slice | null | 42.66 | 46.41 | +7.84 [+7.15, +9.97] | +8.78 | +7.57 | 16 | 7.22 | +8.78 | 0.02 | yes |
| legacy → develop | put_slice | text | 747.26 | 746.20 | +0.54 [-1.19, +1.60] | +1.08 | -1.20 | 9 | 6.93 | +0.55 | 0.02 | no |
| legacy → first | put_slice | text | 747.26 | 745.22 | -0.09 [-2.77, +2.20] | -1.03 | +1.30 | 8 | 7.03 | -0.09 | 0.01 | no |
| develop → first | put_slice | text | 746.20 | 745.22 | -1.30 [-3.10, +2.60] | -2.78 | +2.72 | 10 | 6.93 | -1.30 | 0.01 | no |

### 119 control series 2 (quiet)

2026-12-29T09:53:58Z to 2026-12-29T09:55:04Z, cpu3 100.00% busy, cpu7 0.86% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.45 | 41.52 | -17.59 [-18.89, -17.00] | -17.26 | -17.85 | 16 | 5.29 | -17.59 | 0.02 | yes |
| legacy → first | put_slice | null | 50.45 | 45.69 | -9.80 [-10.72, -9.20] | -9.54 | -10.27 | 16 | 3.13 | -9.73 | 0.02 | yes |
| develop → first | put_slice | null | 41.52 | 45.69 | +9.39 [+8.68, +10.22] | +8.79 | +9.63 | 16 | 4.11 | +9.39 | 0.02 | yes |
| legacy → develop | put_slice | text | 728.13 | 719.39 | -1.37 [-1.84, -0.74] | -1.69 | -1.19 | 13 | 4.60 | -1.37 | 0.02 | no |
| legacy → first | put_slice | text | 728.13 | 728.05 | -0.61 [-1.08, +0.88] | -0.83 | -0.08 | 10 | 4.51 | -0.59 | 0.03 | no |
| develop → first | put_slice | text | 719.39 | 728.05 | +0.62 [-0.03, +1.65] | +0.42 | +1.20 | 12 | 4.10 | +0.62 | 0.02 | no |

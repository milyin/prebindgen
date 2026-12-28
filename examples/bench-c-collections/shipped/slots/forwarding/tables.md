# Paired public and diagnostic calls

## Series 1

2026-12-28T12:23:04Z to 2026-12-28T12:26:59Z
cpu3 100.00% busy
cpu7 5.46% busy
2026-12-28T12:26:59Z to 2026-12-28T12:30:01Z
cpu3 100.00% busy
cpu7 7.98% busy

### Normal releases, develop vs legacy

| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| put_by_read | null | 10.55 | 11.04 | +4.87 [+4.15, +5.90] | +4.25 | +5.79 | 16 | 8.42 | +4.87 | 0.01 | no |
| put_by_read | text | 29.94 | 29.93 | +0.39 [-1.00, +1.54] | +0.13 | +0.39 | 9 | 12.17 | +0.38 | 0.01 | no |
| put_by_read_and_update | null | 12.37 | 11.83 | -3.44 [-4.83, +0.69] | -1.95 | -3.44 | 11 | 19.96 | -3.44 | 0.02 | no |
| put_by_read_and_update | text | 30.79 | 30.85 | +0.42 [-0.64, +1.85] | +0.69 | +0.36 | 8 | 9.27 | +0.42 | 0.01 | no |
| get_into_init | null | 4.01 | 4.33 | +8.89 [+6.14, +10.01] | +7.57 | +9.38 | 15 | 8.13 | +8.89 | 0.02 | yes |
| get_into_init | text | 22.24 | 22.49 | +0.97 [-0.59, +1.66] | +0.60 | +1.36 | 11 | 8.08 | +0.97 | 0.02 | no |
| get_into_uninit | null | 3.61 | 4.05 | +11.35 [+7.92, +15.64] | +10.86 | +12.10 | 15 | 15.12 | +11.35 | 0.01 | no |
| get_into_uninit | text | 21.53 | 21.58 | -0.33 [-1.37, +3.88] | -0.59 | +0.72 | 9 | 25.34 | -0.33 | 0.01 | no |
| put_slice | null | 51.49 | 42.54 | -17.14 [-17.75, -14.18] | -17.14 | -16.93 | 15 | 13.34 | -17.13 | 0.02 | yes |
| put_slice | text | 752.35 | 729.70 | -2.09 [-5.50, -0.87] | -1.90 | -3.75 | 13 | 40.34 | -2.09 | 0.02 | no |
| callback_vec | null | 18.54 | 21.87 | +18.71 [+17.60, +21.99] | +18.73 | +18.71 | 16 | 8.85 | +18.63 | 0.02 | yes |
| callback_vec | text | 33.58 | 26.34 | -22.30 [-23.58, -21.53] | -22.32 | -22.13 | 16 | 11.71 | -22.29 | 0.02 | yes |

### Entry 0, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.80 | 10.83 | +0.17 [-1.69, +1.66] | -1.19 | +1.24 | 9 | 44.61 | +0.17 | 0.01 | no |
| develop direct vs legacy direct | put_by_read | null | 10.24 | 10.33 | +1.32 [+0.03, +4.33] | +3.40 | +0.31 | 12 | 16.04 | +1.32 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.80 | 10.24 | -4.69 [-8.70, -4.23] | -6.78 | -4.13 | 15 | 30.67 | -4.69 | 0.01 | no |
| develop direct vs develop generated | put_by_read | null | 10.83 | 10.33 | -4.40 [-5.31, -2.97] | -4.25 | -4.64 | 15 | 23.09 | -4.41 | 0.01 | no |

### Entry 0, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.92 | 11.01 | +0.76 [-4.05, +3.13] | +0.98 | +0.70 | 11 | 12.16 | +0.75 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.84 | 10.82 | -0.04 [-0.71, +0.84] | -0.04 | -0.12 | 8 | 18.04 | -0.03 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.92 | 10.84 | -0.04 [-3.03, +0.80] | -0.04 | -0.48 | 8 | 11.06 | -0.04 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 11.01 | 10.82 | -1.40 [-3.31, +3.10] | -1.65 | -1.40 | 11 | 15.46 | -1.40 | 0.02 | no |

### Entry 32, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.83 | 10.90 | -0.43 [-1.40, +1.30] | -0.43 | -0.24 | 9 | 20.63 | -0.43 | 0.01 | no |
| develop direct vs legacy direct | put_by_read | null | 10.33 | 10.31 | +0.10 [-2.65, +1.62] | +0.12 | -0.15 | 9 | 14.26 | +0.10 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.83 | 10.33 | -5.49 [-6.17, -2.68] | -5.04 | -5.73 | 13 | 20.99 | -5.49 | 0.01 | no |
| develop direct vs develop generated | put_by_read | null | 10.90 | 10.31 | -4.41 [-5.80, -2.95] | -4.41 | -4.70 | 14 | 10.17 | -4.42 | 0.02 | no |

### Entry 32, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 11.11 | 11.08 | -0.50 [-4.87, +0.65] | -2.07 | -0.02 | 10 | 12.88 | -0.50 | 0.03 | no |
| develop direct vs legacy direct | put_by_read | null | 10.94 | 11.00 | -0.19 [-0.64, +0.94] | +0.48 | -0.52 | 9 | 8.71 | -0.20 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 11.11 | 10.94 | -2.13 [-4.54, -0.20] | -2.31 | -1.50 | 12 | 10.82 | -2.12 | 0.01 | no |
| develop direct vs develop generated | put_by_read | null | 11.08 | 11.00 | -0.60 [-1.63, +1.17] | +0.64 | -1.12 | 9 | 12.72 | -0.59 | 0.03 | no |

### Placement, offset 32 vs 0 with the other offset fixed

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy generated, entry moves, writer 0 | put_by_read | null | 10.80 | 10.83 | -0.15 [-2.31, +2.03] | -1.30 | +2.74 | 9 | 33.17 | -0.15 | 0.01 | no |
| legacy generated, writer moves, entry 0 | put_by_read | null | 10.80 | 10.92 | +1.04 [-0.45, +2.56] | -0.41 | +2.06 | 10 | 14.97 | +1.04 | 0.03 | no |
| legacy generated, entry moves, writer 32 | put_by_read | null | 10.92 | 11.11 | +1.00 [-0.47, +3.54] | +2.92 | +0.66 | 12 | 12.43 | +0.99 | 0.02 | no |
| legacy generated, writer moves, entry 32 | put_by_read | null | 10.83 | 11.11 | +1.62 [-1.46, +3.42] | +2.50 | -0.30 | 11 | 12.85 | +1.62 | 0.01 | no |
| legacy direct, entry moves, writer 0 | put_by_read | null | 10.24 | 10.33 | +1.51 [+0.35, +5.36] | +1.49 | +1.51 | 13 | 20.05 | +1.51 | 0.01 | no |
| legacy direct, writer moves, entry 0 | put_by_read | null | 10.24 | 10.84 | +5.52 [+4.69, +6.66] | +5.52 | +5.81 | 15 | 16.04 | +5.51 | 0.01 | no |
| legacy direct, entry moves, writer 32 | put_by_read | null | 10.84 | 10.94 | +0.18 [-0.28, +1.82] | +0.18 | +0.36 | 9 | 8.88 | +0.18 | 0.01 | no |
| legacy direct, writer moves, entry 32 | put_by_read | null | 10.33 | 10.94 | +4.50 [+0.43, +7.29] | +5.57 | +4.50 | 12 | 14.26 | +4.51 | 0.02 | no |
| develop generated, entry moves, writer 0 | put_by_read | null | 10.83 | 10.90 | -0.08 [-1.35, +2.10] | +0.01 | -0.08 | 8 | 23.03 | -0.08 | 0.01 | no |
| develop generated, writer moves, entry 0 | put_by_read | null | 10.83 | 11.01 | +1.07 [+0.50, +2.67] | +0.93 | +1.25 | 13 | 13.28 | +1.06 | 0.02 | no |
| develop generated, entry moves, writer 32 | put_by_read | null | 11.01 | 11.08 | +0.94 [-1.35, +1.59] | +0.79 | +1.00 | 10 | 13.30 | +0.94 | 0.03 | no |
| develop generated, writer moves, entry 32 | put_by_read | null | 10.90 | 11.08 | +1.35 [-1.37, +2.68] | +1.35 | +1.53 | 11 | 16.88 | +1.35 | 0.02 | no |
| develop direct, entry moves, writer 0 | put_by_read | null | 10.33 | 10.31 | -0.21 [-2.46, +1.65] | -1.94 | +0.09 | 10 | 9.52 | -0.20 | 0.02 | no |
| develop direct, writer moves, entry 0 | put_by_read | null | 10.33 | 10.82 | +4.24 [+1.95, +6.90] | +3.12 | +5.35 | 13 | 18.04 | +4.24 | 0.02 | no |
| develop direct, entry moves, writer 32 | put_by_read | null | 10.82 | 11.00 | +0.49 [-0.48, +1.62] | +1.28 | +0.10 | 10 | 15.27 | +0.50 | 0.02 | no |
| develop direct, writer moves, entry 32 | put_by_read | null | 10.31 | 11.00 | +5.25 [+4.10, +7.14] | +6.45 | +4.97 | 14 | 8.31 | +5.25 | 0.01 | no |

## Series 2

2026-12-28T12:32:57Z to 2026-12-28T12:36:53Z
cpu3 100.00% busy
cpu7 26.56% busy
2026-12-28T12:36:53Z to 2026-12-28T12:42:51Z
cpu3 73.96% busy
cpu7 52.88% busy

### Normal releases, develop vs legacy

| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| put_by_read | null | 11.26 | 11.97 | +4.21 [-12.58, +18.31] | +18.31 | -6.41 | 10 | 36.88 | +4.22 | 0.02 | no |
| put_by_read | text | 32.53 | 31.73 | -0.98 [-23.32, +4.40] | -8.95 | +0.92 | 9 | 37.94 | -0.69 | 0.03 | no |
| put_by_read_and_update | null | 13.48 | 12.55 | -5.75 [-13.00, -2.65] | -5.75 | -7.14 | 13 | 34.02 | -5.75 | 0.01 | no |
| put_by_read_and_update | text | 35.18 | 35.03 | -1.27 [-9.82, +4.12] | -6.86 | +2.41 | 10 | 35.76 | -1.27 | 0.03 | no |
| get_into_init | null | 4.31 | 4.66 | +2.90 [-12.44, +10.85] | -2.60 | +2.90 | 9 | 40.48 | +2.90 | 0.03 | no |
| get_into_init | text | 24.10 | 24.85 | +3.62 [-5.19, +26.36] | -2.09 | +21.93 | 10 | 29.03 | +3.62 | 0.02 | no |
| get_into_uninit | null | 4.17 | 4.54 | +10.71 [+4.75, +18.99] | +10.71 | +11.00 | 13 | 41.68 | +10.70 | 0.01 | no |
| get_into_uninit | text | 24.66 | 23.32 | -3.66 [-14.19, +1.50] | +1.19 | -7.30 | 10 | 35.91 | -5.15 | 0.04 | no |
| put_slice | null | 56.61 | 45.93 | -14.70 [-17.87, -7.22] | -12.24 | -16.10 | 15 | 42.13 | -14.69 | 0.05 | no |
| put_slice | text | 815.42 | 827.93 | -0.46 [-9.56, +14.09] | -2.21 | +5.58 | 8 | 34.85 | -0.76 | 0.25 | no |
| callback_vec | null | 20.33 | 24.92 | +23.12 [+18.01, +40.92] | +22.73 | +24.39 | 15 | 45.73 | +23.12 | 0.03 | no |
| callback_vec | text | 39.71 | 30.48 | -24.30 [-29.03, -17.97] | -26.78 | -20.45 | 16 | 31.94 | -25.59 | 0.03 | no |

### Entry 0, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 11.12 | 11.57 | -0.60 [-5.15, +10.06] | -5.31 | +6.54 | 9 | 63.29 | +1.78 | 9.06 | no |
| develop direct vs legacy direct | put_by_read | null | 10.67 | 10.54 | -1.06 [-12.43, +3.29] | -9.98 | +1.44 | 10 | 65.53 | -0.07 | 17.48 | no |
| legacy direct vs legacy generated | put_by_read | null | 11.12 | 10.67 | -6.45 [-8.07, -0.94] | -4.67 | -6.45 | 12 | 77.84 | -4.58 | 9.39 | no |
| develop direct vs develop generated | put_by_read | null | 11.57 | 10.54 | -5.39 [-8.38, -2.87] | -4.79 | -5.39 | 13 | 49.04 | -5.68 | 10.37 | no |

### Entry 0, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 11.39 | 11.70 | +1.82 [-4.25, +14.88] | -0.07 | +2.74 | 9 | 63.58 | +0.67 | 23.62 | no |
| develop direct vs legacy direct | put_by_read | null | 11.12 | 12.14 | +1.01 [-4.19, +23.41] | -0.78 | +12.10 | 9 | 73.95 | +0.74 | 29.94 | no |
| legacy direct vs legacy generated | put_by_read | null | 11.39 | 11.12 | -1.65 [-12.33, +25.08] | -1.47 | -2.90 | 10 | 67.66 | -3.28 | 23.41 | no |
| develop direct vs develop generated | put_by_read | null | 11.70 | 12.14 | -1.81 [-6.16, +22.55] | -2.14 | +10.02 | 9 | 72.48 | -1.81 | 31.05 | no |

### Entry 32, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 12.96 | 12.56 | -2.51 [-15.05, +10.71] | +2.08 | -3.47 | 9 | 66.36 | -0.09 | 35.77 | no |
| develop direct vs legacy direct | put_by_read | null | 13.40 | 13.65 | -4.46 [-6.76, +5.94] | -1.74 | -5.75 | 9 | 73.19 | -5.13 | 35.20 | no |
| legacy direct vs legacy generated | put_by_read | null | 12.96 | 13.40 | -1.37 [-4.93, +3.89] | -4.74 | -0.13 | 10 | 71.81 | +2.68 | 36.72 | no |
| develop direct vs develop generated | put_by_read | null | 12.56 | 13.65 | -0.48 [-4.39, +10.32] | -0.76 | -0.14 | 8 | 63.99 | -2.84 | 31.49 | no |

### Entry 32, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 16.36 | 11.74 | -0.25 [-20.79, +4.88] | -10.46 | +1.74 | 8 | 54.42 | -0.78 | 15.49 | no |
| develop direct vs legacy direct | put_by_read | null | 14.26 | 11.84 | -7.14 [-27.19, +0.89] | -3.79 | -10.84 | 11 | 48.05 | -4.21 | 25.43 | no |
| legacy direct vs legacy generated | put_by_read | null | 16.36 | 14.26 | -0.50 [-21.54, +13.98] | -11.12 | +4.05 | 8 | 53.43 | -4.35 | 24.36 | no |
| develop direct vs develop generated | put_by_read | null | 11.74 | 11.84 | -7.63 [-17.72, +7.93] | -4.41 | -15.81 | 11 | 57.09 | -4.41 | 15.12 | no |

### Placement, offset 32 vs 0 with the other offset fixed

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy generated, entry moves, writer 0 | put_by_read | null | 11.12 | 12.96 | +8.59 [-6.37, +29.19] | +1.21 | +14.76 | 10 | 71.07 | +0.23 | 20.00 | no |
| legacy generated, writer moves, entry 0 | put_by_read | null | 11.12 | 11.39 | -0.96 [-19.62, +29.16] | -8.74 | +1.40 | 8 | 76.61 | +0.93 | 9.03 | no |
| legacy generated, entry moves, writer 32 | put_by_read | null | 11.39 | 16.36 | +13.02 [-5.06, +40.82] | +13.75 | +11.42 | 10 | 61.66 | +11.42 | 15.49 | no |
| legacy generated, writer moves, entry 32 | put_by_read | null | 12.96 | 16.36 | +2.00 [-10.36, +23.41] | +10.39 | +0.25 | 9 | 65.64 | +8.27 | 24.56 | no |
| legacy direct, entry moves, writer 0 | put_by_read | null | 10.67 | 13.40 | +11.16 [-2.39, +35.86] | +3.30 | +22.35 | 12 | 84.32 | +6.69 | 34.68 | no |
| legacy direct, writer moves, entry 0 | put_by_read | null | 10.67 | 11.12 | +7.23 [-10.54, +18.39] | -2.05 | +11.43 | 11 | 75.97 | +4.69 | 23.41 | no |
| legacy direct, entry moves, writer 32 | put_by_read | null | 11.12 | 14.26 | +10.67 [-2.35, +21.00] | -0.08 | +15.09 | 11 | 52.16 | +10.39 | 25.43 | no |
| legacy direct, writer moves, entry 32 | put_by_read | null | 13.40 | 14.26 | +4.21 [-9.62, +22.01] | -2.82 | +8.75 | 10 | 70.10 | +1.73 | 30.70 | no |
| develop generated, entry moves, writer 0 | put_by_read | null | 11.57 | 12.56 | +3.31 [-13.27, +34.34] | +15.36 | +3.31 | 8 | 58.36 | -2.53 | 15.90 | no |
| develop generated, writer moves, entry 0 | put_by_read | null | 11.57 | 11.70 | +1.51 [-9.07, +12.99] | +1.00 | +4.68 | 10 | 49.61 | +0.90 | 17.32 | no |
| develop generated, entry moves, writer 32 | put_by_read | null | 11.70 | 11.74 | -0.30 [-7.55, +13.39] | -1.72 | +5.93 | 8 | 57.09 | -0.30 | 17.27 | no |
| develop generated, writer moves, entry 32 | put_by_read | null | 12.56 | 11.74 | +5.41 [-28.17, +17.74] | -11.47 | +12.77 | 11 | 58.25 | +6.53 | 15.99 | no |
| develop direct, entry moves, writer 0 | put_by_read | null | 10.54 | 13.65 | +21.75 [-3.19, +47.11] | +24.35 | +21.75 | 10 | 52.77 | +0.66 | 26.01 | no |
| develop direct, writer moves, entry 0 | put_by_read | null | 10.54 | 12.14 | +14.91 [+3.27, +31.68] | +4.17 | +22.94 | 13 | 71.92 | +5.17 | 29.94 | no |
| develop direct, entry moves, writer 32 | put_by_read | null | 12.14 | 11.84 | -1.17 [-18.01, +4.67] | -1.10 | -4.94 | 10 | 74.04 | -0.88 | 29.94 | no |
| develop direct, writer moves, entry 32 | put_by_read | null | 13.65 | 11.84 | -3.88 [-18.23, +1.70] | -12.73 | -2.40 | 10 | 71.30 | -0.71 | 26.01 | no |

## Series 3

2026-12-28T12:43:07Z to 2026-12-28T12:53:14Z
cpu3 80.67% busy
cpu7 70.28% busy
2026-12-28T12:53:14Z to 2026-12-28T12:59:44Z
cpu3 58.55% busy
cpu7 16.30% busy

### Normal releases, develop vs legacy

| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| put_by_read | null | 19.24 | 19.96 | +5.60 [-11.31, +10.63] | +10.91 | +2.29 | 9 | 46.02 | +8.72 | 52.19 | no |
| put_by_read | text | 53.00 | 55.48 | +3.61 [-17.48, +6.75] | +4.16 | +2.98 | 10 | 38.03 | +4.61 | 49.98 | no |
| put_by_read_and_update | null | 22.23 | 21.35 | -6.42 [-19.06, -0.63] | -6.43 | -4.12 | 13 | 50.01 | -5.82 | 40.93 | no |
| put_by_read_and_update | text | 54.32 | 58.34 | +3.10 [-1.44, +6.99] | +4.77 | +1.12 | 10 | 33.99 | +2.77 | 41.03 | no |
| get_into_init | null | 7.23 | 7.15 | +1.95 [-3.83, +11.07] | +0.47 | +2.32 | 8 | 45.02 | +6.06 | 50.27 | no |
| get_into_init | text | 39.62 | 39.57 | -4.11 [-14.55, +2.47] | -9.58 | +1.35 | 9 | 51.14 | +0.57 | 54.99 | no |
| get_into_uninit | null | 6.43 | 6.98 | +4.98 [+0.11, +10.14] | +4.58 | +4.98 | 12 | 75.74 | +5.75 | 50.29 | no |
| get_into_uninit | text | 38.09 | 38.21 | -1.38 [-12.56, +6.89] | +7.13 | -3.62 | 10 | 55.92 | +2.91 | 41.52 | no |
| put_slice | null | 87.11 | 79.96 | -16.77 [-18.78, -7.24] | -17.18 | -13.10 | 13 | 51.86 | -10.85 | 51.79 | no |
| put_slice | text | 1408.68 | 1350.54 | +5.15 [-5.16, +23.35] | +6.58 | +4.24 | 10 | 48.61 | +0.99 | 49.91 | no |
| callback_vec | null | 31.68 | 42.59 | +36.90 [+18.09, +59.48] | +36.90 | +31.64 | 15 | 52.43 | +36.48 | 49.62 | no |
| callback_vec | text | 54.82 | 40.37 | -27.66 [-39.02, -21.33] | -28.63 | -26.22 | 16 | 61.86 | -33.51 | 52.85 | no |

### Entry 0, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.72 | 10.81 | +1.33 [-0.90, +1.89] | -0.07 | +1.60 | 10 | 12.72 | +1.14 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.22 | 10.29 | +0.36 [-1.42, +2.52] | -0.53 | +0.87 | 9 | 33.90 | +0.35 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.72 | 10.22 | -4.72 [-5.47, -2.22] | -2.93 | -5.26 | 13 | 39.56 | -4.72 | 0.01 | no |
| develop direct vs develop generated | put_by_read | null | 10.81 | 10.29 | -4.93 [-6.11, +0.73] | -1.95 | -5.53 | 11 | 13.40 | -4.93 | 0.02 | no |

### Entry 0, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 11.01 | 10.94 | -0.74 [-2.81, +1.07] | -1.50 | -0.64 | 10 | 47.92 | -0.75 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.79 | 10.80 | +0.28 [-3.53, +0.95] | -0.77 | +0.30 | 8 | 31.84 | +0.27 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 11.01 | 10.79 | -1.82 [-6.06, -0.95] | -5.73 | -1.50 | 13 | 31.90 | -1.82 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.94 | 10.80 | -2.37 [-2.91, +0.64] | -2.70 | -0.37 | 11 | 47.86 | -2.39 | 0.01 | no |

### Entry 32, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.91 | 10.82 | -1.07 [-5.37, +1.10] | -2.03 | +0.02 | 10 | 33.27 | -0.47 | 0.04 | no |
| develop direct vs legacy direct | put_by_read | null | 10.28 | 10.31 | -0.22 [-3.40, +0.65] | -1.42 | -0.22 | 8 | 22.38 | -0.21 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.91 | 10.28 | -6.19 [-7.34, -2.76] | -3.10 | -6.69 | 15 | 36.05 | -5.68 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.82 | 10.31 | -6.52 [-7.72, -3.56] | -4.95 | -6.92 | 15 | 20.05 | -6.21 | 0.01 | no |

### Entry 32, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.92 | 10.99 | +0.21 [-2.56, +3.70] | +0.59 | -0.59 | 9 | 17.55 | +0.21 | 0.01 | no |
| develop direct vs legacy direct | put_by_read | null | 10.99 | 10.71 | +0.07 [-5.63, +2.18] | +0.65 | -2.77 | 8 | 23.61 | +0.06 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.92 | 10.99 | -1.23 [-2.96, +4.32] | -2.86 | +1.70 | 9 | 11.51 | -1.25 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.99 | 10.71 | -2.53 [-3.04, -0.33] | -2.44 | -2.64 | 12 | 24.59 | -2.53 | 0.02 | no |

### Placement, offset 32 vs 0 with the other offset fixed

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy generated, entry moves, writer 0 | put_by_read | null | 10.72 | 10.91 | +1.98 [-0.50, +11.51] | +1.79 | +2.29 | 11 | 40.22 | +1.50 | 0.02 | no |
| legacy generated, writer moves, entry 0 | put_by_read | null | 10.72 | 11.01 | +2.38 [-0.48, +5.79] | +6.64 | +1.43 | 11 | 29.29 | +2.38 | 0.02 | no |
| legacy generated, entry moves, writer 32 | put_by_read | null | 11.01 | 10.92 | -1.41 [-4.08, +1.83] | -2.49 | +0.28 | 11 | 27.32 | -1.41 | 0.02 | no |
| legacy generated, writer moves, entry 32 | put_by_read | null | 10.91 | 10.92 | +0.67 [-5.41, +4.12] | +1.59 | +0.00 | 10 | 35.91 | +0.68 | 0.02 | no |
| legacy direct, entry moves, writer 0 | put_by_read | null | 10.22 | 10.28 | +0.17 [-2.00, +3.70] | +0.64 | +0.17 | 10 | 35.81 | +0.16 | 0.01 | no |
| legacy direct, writer moves, entry 0 | put_by_read | null | 10.22 | 10.79 | +5.05 [+2.77, +8.68] | +5.98 | +4.74 | 14 | 36.07 | +5.04 | 0.02 | no |
| legacy direct, entry moves, writer 32 | put_by_read | null | 10.79 | 10.99 | +2.56 [-2.37, +7.96] | -1.42 | +3.55 | 10 | 30.78 | +2.58 | 0.02 | no |
| legacy direct, writer moves, entry 32 | put_by_read | null | 10.28 | 10.99 | +5.27 [+0.53, +10.45] | +2.58 | +7.37 | 12 | 23.59 | +5.25 | 0.02 | no |
| develop generated, entry moves, writer 0 | put_by_read | null | 10.81 | 10.82 | +1.15 [-1.72, +3.97] | +1.96 | +1.15 | 10 | 20.21 | +0.92 | 0.03 | no |
| develop generated, writer moves, entry 0 | put_by_read | null | 10.81 | 10.94 | +1.27 [-0.34, +3.73] | +3.87 | +0.07 | 11 | 24.06 | +1.27 | 0.02 | no |
| develop generated, entry moves, writer 32 | put_by_read | null | 10.94 | 10.99 | +0.46 [-1.74, +3.55] | -1.39 | +0.99 | 9 | 40.97 | +0.47 | 0.02 | no |
| develop generated, writer moves, entry 32 | put_by_read | null | 10.82 | 10.99 | +1.19 [-0.48, +6.15] | +2.58 | -0.17 | 11 | 21.20 | +1.19 | 0.02 | no |
| develop direct, entry moves, writer 0 | put_by_read | null | 10.29 | 10.31 | -0.08 [-5.09, +1.10] | -2.43 | -0.01 | 8 | 12.88 | -0.08 | 0.01 | no |
| develop direct, writer moves, entry 0 | put_by_read | null | 10.29 | 10.80 | +5.71 [+0.15, +8.30] | +7.39 | +4.53 | 12 | 18.92 | +5.72 | 0.01 | no |
| develop direct, entry moves, writer 32 | put_by_read | null | 10.80 | 10.71 | -0.23 [-1.23, +1.12] | -0.50 | +0.05 | 10 | 26.33 | -0.22 | 0.01 | no |
| develop direct, writer moves, entry 32 | put_by_read | null | 10.31 | 10.71 | +4.55 [+4.19, +10.98] | +4.55 | +4.81 | 15 | 22.21 | +4.58 | 0.01 | no |

## Series 4

2026-12-28T13:06:32Z to 2026-12-28T13:10:44Z
cpu3 96.90% busy
cpu7 2.02% busy
2026-12-28T13:10:44Z to 2026-12-28T13:14:12Z
cpu3 91.46% busy
cpu7 4.38% busy

### Normal releases, develop vs legacy

| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| put_by_read | null | 10.42 | 10.89 | +4.33 [+3.90, +4.93] | +4.12 | +4.53 | 15 | 3.84 | +4.28 | 0.03 | yes |
| put_by_read | text | 29.36 | 29.36 | +0.21 [-0.30, +1.02] | +0.33 | +0.20 | 10 | 3.74 | +0.20 | 0.02 | no |
| put_by_read_and_update | null | 12.32 | 11.81 | -4.55 [-5.10, -3.44] | -3.69 | -4.68 | 16 | 5.89 | -4.55 | 0.02 | no |
| put_by_read_and_update | text | 30.47 | 30.44 | +0.12 [-0.85, +1.67] | -0.33 | +0.97 | 8 | 7.60 | +0.12 | 0.02 | no |
| get_into_init | null | 3.93 | 4.28 | +9.12 [+8.26, +9.51] | +8.89 | +9.31 | 15 | 10.62 | +9.19 | 0.02 | no |
| get_into_init | text | 21.98 | 22.23 | +1.04 [-0.39, +2.30] | +0.29 | +1.72 | 11 | 4.22 | +1.03 | 0.02 | no |
| get_into_uninit | null | 3.60 | 3.99 | +10.69 [+7.52, +11.49] | +10.90 | +10.34 | 15 | 12.08 | +10.69 | 0.03 | no |
| get_into_uninit | text | 21.46 | 21.23 | -1.10 [-1.91, -0.29] | -1.31 | -1.03 | 13 | 9.87 | -1.10 | 0.01 | no |
| put_slice | null | 50.61 | 41.88 | -17.12 [-17.72, -16.33] | -17.20 | -17.06 | 16 | 9.23 | -17.13 | 0.02 | yes |
| put_slice | text | 732.12 | 720.79 | -1.57 [-2.10, +1.56] | +1.77 | -2.08 | 11 | 8.84 | -1.57 | 0.02 | no |
| callback_vec | null | 18.23 | 21.71 | +18.91 [+18.33, +20.06] | +19.04 | +18.71 | 16 | 3.43 | +18.93 | 0.02 | yes |
| callback_vec | text | 33.20 | 25.94 | -21.80 [-22.90, -21.20] | -21.84 | -21.80 | 16 | 4.14 | -21.81 | 0.03 | yes |

### Entry 0, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.65 | 10.80 | +1.41 [+0.22, +1.94] | +1.19 | +1.62 | 12 | 10.72 | +1.41 | 0.01 | no |
| develop direct vs legacy direct | put_by_read | null | 10.25 | 10.23 | -0.37 [-1.29, +0.74] | +0.24 | -0.84 | 9 | 9.29 | -0.37 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.65 | 10.25 | -3.47 [-5.52, -1.80] | -3.07 | -3.73 | 12 | 11.66 | -3.62 | 0.03 | no |
| develop direct vs develop generated | put_by_read | null | 10.80 | 10.23 | -5.35 [-6.14, -4.49] | -4.53 | -5.59 | 15 | 8.50 | -5.36 | 0.01 | no |

### Entry 0, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.78 | 10.92 | +0.89 [-0.23, +2.16] | +1.70 | +0.76 | 11 | 10.51 | +0.88 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.69 | 10.69 | -0.88 [-1.95, +0.51] | -0.37 | -2.18 | 11 | 8.30 | -0.88 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.78 | 10.69 | -0.67 [-2.32, +0.47] | -1.29 | -0.52 | 11 | 8.30 | -0.68 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.92 | 10.69 | -1.83 [-2.92, -1.48] | -1.64 | -1.90 | 14 | 10.73 | -1.84 | 0.02 | no |

### Entry 32, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.81 | 10.71 | -1.49 [-3.27, -1.01] | -1.23 | -1.64 | 14 | 8.50 | -1.44 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.17 | 10.25 | +0.23 [-1.20, +2.25] | +0.06 | +1.28 | 9 | 6.54 | +0.23 | 0.03 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.81 | 10.17 | -6.03 [-7.33, -4.96] | -5.62 | -7.07 | 16 | 11.48 | -5.63 | 0.03 | no |
| develop direct vs develop generated | put_by_read | null | 10.71 | 10.25 | -4.21 [-4.89, -2.41] | -4.54 | -3.09 | 15 | 4.60 | -4.21 | 0.02 | no |

### Entry 32, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 11.00 | 10.95 | -0.16 [-2.90, +0.74] | -0.16 | -0.59 | 8 | 11.68 | -0.17 | 0.03 | no |
| develop direct vs legacy direct | put_by_read | null | 10.77 | 10.72 | -0.45 [-2.03, +0.62] | -0.25 | -0.61 | 10 | 25.02 | -0.43 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 11.00 | 10.77 | -1.83 [-3.59, +2.61] | -0.55 | -2.27 | 11 | 25.21 | -1.82 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.95 | 10.72 | -1.57 [-2.51, -0.58] | -1.46 | -1.99 | 14 | 7.72 | -1.57 | 0.02 | no |

### Placement, offset 32 vs 0 with the other offset fixed

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy generated, entry moves, writer 0 | put_by_read | null | 10.65 | 10.81 | +2.52 [+0.52, +3.85] | +1.78 | +2.85 | 12 | 12.51 | +1.96 | 0.02 | no |
| legacy generated, writer moves, entry 0 | put_by_read | null | 10.65 | 10.78 | +1.39 [-0.26, +2.81] | +1.39 | +1.55 | 12 | 11.66 | +1.39 | 0.02 | no |
| legacy generated, entry moves, writer 32 | put_by_read | null | 10.78 | 11.00 | +1.22 [-0.26, +2.28] | +1.22 | +0.87 | 10 | 11.68 | +1.21 | 0.03 | no |
| legacy generated, writer moves, entry 32 | put_by_read | null | 10.81 | 11.00 | +1.61 [-1.24, +4.29] | +2.34 | +0.26 | 11 | 12.22 | +1.74 | 0.03 | no |
| legacy direct, entry moves, writer 0 | put_by_read | null | 10.25 | 10.17 | -0.81 [-2.45, +0.37] | -0.99 | -0.54 | 11 | 9.99 | -0.71 | 0.03 | no |
| legacy direct, writer moves, entry 0 | put_by_read | null | 10.25 | 10.69 | +4.26 [+3.09, +5.90] | +4.13 | +4.92 | 15 | 8.44 | +4.37 | 0.02 | no |
| legacy direct, entry moves, writer 32 | put_by_read | null | 10.69 | 10.77 | +0.84 [-1.12, +4.09] | +2.23 | -0.24 | 11 | 10.41 | +0.82 | 0.02 | no |
| legacy direct, writer moves, entry 32 | put_by_read | null | 10.17 | 10.77 | +5.45 [+4.48, +9.95] | +8.51 | +4.76 | 15 | 16.97 | +5.44 | 0.03 | no |
| develop generated, entry moves, writer 0 | put_by_read | null | 10.80 | 10.71 | -1.64 [-2.57, +0.13] | -0.39 | -2.44 | 12 | 5.19 | -1.64 | 0.01 | no |
| develop generated, writer moves, entry 0 | put_by_read | null | 10.80 | 10.92 | +1.54 [-0.03, +2.85] | +1.70 | +1.02 | 11 | 9.02 | +1.54 | 0.01 | no |
| develop generated, entry moves, writer 32 | put_by_read | null | 10.92 | 10.95 | +0.10 [-0.69, +2.04] | +0.38 | +0.10 | 9 | 9.07 | +0.10 | 0.03 | no |
| develop generated, writer moves, entry 32 | put_by_read | null | 10.71 | 10.95 | +3.05 [+1.24, +4.20] | +2.39 | +3.27 | 15 | 4.23 | +3.04 | 0.01 | no |
| develop direct, entry moves, writer 0 | put_by_read | null | 10.23 | 10.25 | +0.22 [-1.11, +1.64] | -0.53 | +0.90 | 8 | 8.26 | +0.12 | 0.02 | no |
| develop direct, writer moves, entry 0 | put_by_read | null | 10.23 | 10.69 | +4.22 [+3.19, +4.98] | +4.10 | +4.47 | 15 | 9.29 | +4.19 | 0.01 | no |
| develop direct, entry moves, writer 32 | put_by_read | null | 10.69 | 10.72 | +0.07 [-0.44, +2.42] | -0.25 | +0.43 | 8 | 9.69 | +0.08 | 0.02 | no |
| develop direct, writer moves, entry 32 | put_by_read | null | 10.25 | 10.72 | +4.21 [+3.84, +4.95] | +4.85 | +3.83 | 16 | 4.88 | +4.21 | 0.02 | no |

## Series 5

2026-12-28T13:14:18Z to 2026-12-28T13:18:25Z
cpu3 98.42% busy
cpu7 1.63% busy
2026-12-28T13:18:25Z to 2026-12-28T13:21:48Z
cpu3 94.67% busy
cpu7 4.73% busy

### Normal releases, develop vs legacy

| Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| put_by_read | null | 10.42 | 10.91 | +4.90 [+4.19, +5.61] | +4.71 | +5.06 | 16 | 5.34 | +4.88 | 0.02 | no |
| put_by_read | text | 29.36 | 29.40 | +0.16 [-0.52, +1.08] | -0.33 | +0.86 | 10 | 3.88 | +0.17 | 0.02 | no |
| put_by_read_and_update | null | 12.25 | 11.79 | -3.60 [-4.64, -1.73] | -3.85 | -2.74 | 14 | 8.62 | -3.72 | 0.02 | no |
| put_by_read_and_update | text | 30.38 | 30.45 | +0.26 [-0.74, +0.72] | +0.17 | +0.41 | 10 | 4.00 | +0.26 | 0.02 | no |
| get_into_init | null | 3.91 | 4.26 | +9.40 [+8.47, +11.93] | +9.98 | +8.50 | 16 | 13.35 | +9.40 | 0.01 | no |
| get_into_init | text | 22.02 | 22.17 | +0.91 [-1.02, +1.57] | +0.37 | +1.59 | 10 | 8.71 | +1.16 | 0.02 | no |
| get_into_uninit | null | 3.58 | 4.00 | +11.27 [+6.84, +11.95] | +11.50 | +11.01 | 16 | 7.97 | +11.28 | 0.02 | yes |
| get_into_uninit | text | 21.51 | 21.25 | -0.51 [-2.94, +1.23] | -1.80 | -0.24 | 11 | 9.17 | -0.51 | 0.01 | no |
| put_slice | null | 50.69 | 41.89 | -17.34 [-18.15, -16.21] | -17.75 | -16.97 | 15 | 6.38 | -17.34 | 0.01 | yes |
| put_slice | text | 732.93 | 717.09 | -2.49 [-2.90, -1.88] | -2.53 | -2.20 | 13 | 5.87 | -2.50 | 0.01 | no |
| callback_vec | null | 18.25 | 21.55 | +18.05 [+13.82, +18.75] | +18.83 | +15.84 | 16 | 8.38 | +18.05 | 0.03 | yes |
| callback_vec | text | 33.05 | 25.97 | -21.49 [-21.84, -20.80] | -21.10 | -21.70 | 16 | 5.50 | -21.48 | 0.01 | yes |

### Entry 0, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.88 | 10.81 | +0.56 [-1.80, +1.16] | +1.00 | -2.59 | 9 | 21.71 | +0.63 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.32 | 10.28 | +0.23 [-0.78, +0.94] | -0.32 | +0.38 | 9 | 8.37 | +0.23 | 0.03 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.88 | 10.32 | -4.66 [-8.58, -3.77] | -3.66 | -7.59 | 15 | 12.39 | -4.45 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.81 | 10.28 | -5.12 [-5.48, -4.60] | -5.38 | -4.94 | 15 | 4.61 | -5.12 | 0.02 | yes |

### Entry 0, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.89 | 10.97 | +1.25 [-0.06, +1.99] | +0.22 | +1.25 | 12 | 4.81 | +1.24 | 0.03 | no |
| develop direct vs legacy direct | put_by_read | null | 10.68 | 10.74 | +0.20 [-0.21, +2.06] | +0.24 | +0.16 | 10 | 5.43 | +0.21 | 0.02 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.89 | 10.68 | -0.79 [-1.41, -0.55] | -1.41 | -0.69 | 16 | 4.62 | -0.79 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.97 | 10.74 | -1.52 [-1.99, -0.76] | -1.65 | -1.37 | 13 | 5.45 | -1.51 | 0.02 | no |

### Entry 32, writer 0 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.82 | 10.82 | -1.01 [-2.27, +0.37] | -1.33 | -0.69 | 11 | 4.53 | -0.88 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.19 | 10.28 | +0.29 [-0.12, +1.38] | +0.69 | +0.14 | 11 | 5.09 | +0.29 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.82 | 10.19 | -5.47 [-6.66, -4.68] | -6.21 | -4.91 | 15 | 6.48 | -5.35 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 10.82 | 10.28 | -4.20 [-4.69, -3.23] | -4.37 | -3.92 | 16 | 4.13 | -4.20 | 0.01 | yes |

### Entry 32, writer 32 (offsets modulo 64)

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop generated vs legacy generated | put_by_read | null | 10.88 | 11.04 | +0.13 [-0.44, +0.48] | -0.30 | +0.38 | 9 | 4.03 | +0.12 | 0.02 | no |
| develop direct vs legacy direct | put_by_read | null | 10.73 | 10.79 | +0.52 [-0.15, +0.89] | +0.50 | +0.59 | 11 | 3.43 | +0.52 | 0.01 | no |
| legacy direct vs legacy generated | put_by_read | null | 10.88 | 10.73 | -1.91 [-2.12, -1.54] | -2.00 | -1.64 | 16 | 3.26 | -1.91 | 0.02 | no |
| develop direct vs develop generated | put_by_read | null | 11.04 | 10.79 | -1.61 [-2.04, -1.12] | -1.61 | -1.74 | 15 | 4.03 | -1.60 | 0.02 | no |

### Placement, offset 32 vs 0 with the other offset fixed

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy generated, entry moves, writer 0 | put_by_read | null | 10.88 | 10.82 | +0.95 [-2.51, +2.22] | +2.13 | -1.08 | 10 | 21.71 | +0.95 | 0.02 | no |
| legacy generated, writer moves, entry 0 | put_by_read | null | 10.88 | 10.89 | +0.52 [-0.75, +1.36] | +1.41 | -1.68 | 12 | 13.28 | +0.51 | 0.02 | no |
| legacy generated, entry moves, writer 32 | put_by_read | null | 10.89 | 10.88 | +0.88 [+0.59, +1.53] | +0.95 | +0.88 | 13 | 5.16 | +0.88 | 0.02 | no |
| legacy generated, writer moves, entry 32 | put_by_read | null | 10.82 | 10.88 | +0.50 [-0.44, +1.48] | +0.22 | +0.50 | 11 | 6.51 | +0.53 | 0.02 | no |
| legacy direct, entry moves, writer 0 | put_by_read | null | 10.32 | 10.19 | +0.15 [-0.65, +1.41] | -0.13 | +1.01 | 9 | 5.12 | +0.17 | 0.02 | no |
| legacy direct, writer moves, entry 0 | put_by_read | null | 10.32 | 10.68 | +4.76 [+3.53, +5.10] | +4.30 | +5.04 | 14 | 4.62 | +4.76 | 0.02 | yes |
| legacy direct, entry moves, writer 32 | put_by_read | null | 10.68 | 10.73 | -0.13 [-0.47, +0.64] | -0.16 | -0.03 | 9 | 4.25 | -0.13 | 0.01 | no |
| legacy direct, writer moves, entry 32 | put_by_read | null | 10.19 | 10.73 | +4.36 [+3.82, +6.04] | +4.51 | +4.16 | 15 | 4.96 | +4.36 | 0.01 | no |
| develop generated, entry moves, writer 0 | put_by_read | null | 10.81 | 10.82 | -0.44 [-1.09, +0.38] | -0.79 | +0.05 | 9 | 4.01 | -0.44 | 0.02 | no |
| develop generated, writer moves, entry 0 | put_by_read | null | 10.81 | 10.97 | +1.12 [+0.70, +2.04] | +1.12 | +1.16 | 13 | 4.20 | +1.13 | 0.02 | no |
| develop generated, entry moves, writer 32 | put_by_read | null | 10.97 | 11.04 | +0.27 [-1.42, +1.17] | -0.78 | +0.33 | 10 | 4.20 | +0.26 | 0.03 | no |
| develop generated, writer moves, entry 32 | put_by_read | null | 10.82 | 11.04 | +1.68 [+1.05, +2.55] | +1.41 | +1.72 | 14 | 4.04 | +1.67 | 0.02 | no |
| develop direct, entry moves, writer 0 | put_by_read | null | 10.28 | 10.28 | +0.45 [-0.28, +1.42] | +0.25 | +0.72 | 12 | 4.66 | +0.45 | 0.02 | no |
| develop direct, writer moves, entry 0 | put_by_read | null | 10.28 | 10.74 | +4.69 [+4.08, +6.31] | +4.58 | +4.69 | 15 | 9.88 | +4.69 | 0.02 | no |
| develop direct, entry moves, writer 32 | put_by_read | null | 10.74 | 10.79 | +0.49 [-1.11, +1.48] | +0.59 | +0.49 | 11 | 5.56 | +0.49 | 0.02 | no |
| develop direct, writer moves, entry 32 | put_by_read | null | 10.28 | 10.79 | +4.44 [+3.55, +5.29] | +4.68 | +4.36 | 16 | 4.47 | +4.44 | 0.01 | no |

# Paired 16-row writes with and without the writer hint

Positive means slower on the right. Clears applies to one series.

## 106 source bytes

| Build | Heap call | Control call | Entry (bytes) | Writer (bytes) | .text bytes |
|---|---|---|---|---|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 (196) | 0x14b10 (604) | 244544 |
| develop | 0x154d | 0x2231 | 0x74770 (315) | 0x8a730 (604) | 582288 |
| hint | 0x154d | 0x2231 | 0x746b0 (931) | inlined | 582160 |

### 106 heap series 1 (quiet)

2026-12-28T22:41:07Z to 2026-12-28T22:42:08Z, cpu3 100.00% busy, cpu7 3.74% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.67 | 51.55 | +5.78 [+3.52, +7.59] | +6.62 | +5.61 | 12 | 12.52 | +5.78 | 0.02 | no |
| legacy → hint | put_slice | null | 48.67 | 44.19 | -9.98 [-12.05, -9.18] | -10.70 | -9.57 | 16 | 7.72 | -9.57 | 0.03 | yes |
| develop → hint | put_slice | null | 51.55 | 44.19 | -14.86 [-16.03, -14.05] | -15.04 | -14.86 | 16 | 7.17 | -14.88 | 0.02 | yes |
| legacy → develop | put_slice | text | 721.92 | 731.02 | +0.63 [-0.87, +5.20] | +0.51 | +0.80 | 10 | 10.67 | +0.64 | 0.01 | no |
| legacy → hint | put_slice | text | 721.92 | 727.25 | +0.45 [-0.99, +3.33] | +0.22 | +1.40 | 9 | 18.69 | +0.45 | 0.02 | no |
| develop → hint | put_slice | text | 731.02 | 727.25 | -0.83 [-4.92, +2.71] | -1.08 | -0.02 | 9 | 16.63 | -0.83 | 0.01 | no |

### 106 heap series 2 (quiet)

2026-12-28T22:46:11Z to 2026-12-28T22:47:13Z, cpu3 100.00% busy, cpu7 2.06% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.80 | 51.44 | +5.33 [+4.83, +5.95] | +5.77 | +5.09 | 16 | 3.88 | +5.31 | 0.02 | yes |
| legacy → hint | put_slice | null | 48.80 | 43.86 | -9.89 [-10.42, -9.72] | -9.88 | -9.93 | 16 | 4.22 | -9.89 | 0.03 | yes |
| develop → hint | put_slice | null | 51.44 | 43.86 | -14.76 [-14.98, -14.40] | -14.86 | -14.70 | 16 | 4.09 | -14.75 | 0.03 | yes |
| legacy → develop | put_slice | text | 726.01 | 729.83 | +0.19 [-1.74, +1.01] | -1.05 | +0.41 | 9 | 5.78 | +0.18 | 0.02 | no |
| legacy → hint | put_slice | text | 726.01 | 725.77 | -0.91 [-3.18, +1.67] | -2.33 | -0.19 | 9 | 9.08 | -0.91 | 0.02 | no |
| develop → hint | put_slice | text | 729.83 | 725.77 | -0.29 [-1.69, +1.29] | -0.29 | +0.29 | 9 | 4.21 | -0.30 | 0.01 | no |

### 106 control series 1 (quiet)

2026-12-28T22:42:18Z to 2026-12-28T22:43:19Z, cpu3 100.00% busy, cpu7 4.60% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.21 | 52.79 | +7.42 [+4.77, +8.21] | +6.83 | +7.45 | 14 | 4.89 | +7.43 | 0.02 | yes |
| legacy → hint | put_slice | null | 49.21 | 44.52 | -9.39 [-10.92, -8.78] | -9.41 | -9.25 | 15 | 4.85 | -9.40 | 0.03 | yes |
| develop → hint | put_slice | null | 52.79 | 44.52 | -15.15 [-15.59, -14.47] | -15.15 | -15.18 | 16 | 4.05 | -15.13 | 0.01 | yes |
| legacy → develop | put_slice | text | 733.87 | 732.75 | -0.61 [-4.42, +0.19] | -0.61 | -0.88 | 11 | 13.75 | -0.61 | 0.02 | no |
| legacy → hint | put_slice | text | 733.87 | 732.13 | +0.06 [-5.10, +2.36] | +0.41 | -0.40 | 8 | 12.75 | +0.06 | 0.01 | no |
| develop → hint | put_slice | text | 732.75 | 732.13 | -0.07 [-1.58, +1.14] | +0.79 | -1.26 | 8 | 10.23 | +0.25 | 0.03 | no |

### 106 control series 2 (quiet)

2026-12-28T22:47:18Z to 2026-12-28T22:48:20Z, cpu3 100.00% busy, cpu7 3.80% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.95 | 52.68 | +7.05 [+6.46, +7.74] | +7.61 | +6.90 | 16 | 2.24 | +7.05 | 0.02 | yes |
| legacy → hint | put_slice | null | 48.95 | 44.53 | -9.42 [-10.18, -8.27] | -9.87 | -8.89 | 16 | 2.79 | -9.42 | 0.01 | yes |
| develop → hint | put_slice | null | 52.68 | 44.53 | -15.43 [-16.53, -14.68] | -16.24 | -15.12 | 16 | 3.34 | -15.44 | 0.02 | yes |
| legacy → develop | put_slice | text | 730.85 | 726.87 | +0.46 [-3.16, +2.37] | +0.91 | -2.21 | 10 | 10.46 | +0.54 | 0.03 | no |
| legacy → hint | put_slice | text | 730.85 | 727.49 | -0.11 [-3.65, +2.16] | +0.41 | -1.34 | 8 | 13.79 | +1.13 | 0.01 | no |
| develop → hint | put_slice | text | 726.87 | 727.49 | -0.25 [-1.67, +2.88] | +0.07 | -0.25 | 10 | 11.44 | -0.25 | 0.01 | no |

## 119 source bytes

| Build | Heap call | Control call | Entry (bytes) | Writer (bytes) | .text bytes |
|---|---|---|---|---|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 (196) | 0x14b20 (604) | 244544 |
| develop | 0x154d | 0x2231 | 0x747c0 (315) | 0x8a780 (604) | 582288 |
| hint | 0x154d | 0x2231 | 0x74700 (931) | inlined | 582160 |

### 119 heap series 1 (quiet)

2026-12-28T22:43:34Z to 2026-12-28T22:44:38Z, cpu3 100.00% busy, cpu7 3.31% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.03 | 42.82 | -15.41 [-18.15, -11.50] | -12.89 | -17.67 | 15 | 10.63 | -15.42 | 0.03 | yes |
| legacy → hint | put_slice | null | 51.03 | 39.49 | -22.31 [-22.74, -21.90] | -22.27 | -22.44 | 16 | 8.90 | -22.30 | 0.02 | yes |
| develop → hint | put_slice | null | 42.82 | 39.49 | -8.63 [-12.31, -5.98] | -10.74 | -6.60 | 15 | 10.56 | -8.63 | 0.03 | no |
| legacy → develop | put_slice | text | 742.59 | 745.19 | -0.06 [-1.58, +2.79] | -1.06 | +0.88 | 8 | 7.55 | -0.06 | 0.01 | no |
| legacy → hint | put_slice | text | 742.59 | 720.73 | -3.65 [-5.37, -2.27] | -3.23 | -4.56 | 15 | 5.82 | -3.65 | 0.01 | no |
| develop → hint | put_slice | text | 745.19 | 720.73 | -4.21 [-5.86, -2.89] | -3.84 | -4.73 | 14 | 6.75 | -4.21 | 0.01 | no |

### 119 heap series 2 (quiet)

2026-12-28T22:48:25Z to 2026-12-28T22:49:29Z, cpu3 100.00% busy, cpu7 1.31% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.55 | 42.04 | -16.86 [-17.34, -15.87] | -16.39 | -16.98 | 16 | 8.44 | -16.86 | 0.01 | yes |
| legacy → hint | put_slice | null | 50.55 | 39.34 | -21.97 [-22.85, -21.07] | -22.31 | -21.88 | 16 | 5.81 | -21.96 | 0.01 | yes |
| develop → hint | put_slice | null | 42.04 | 39.34 | -6.46 [-8.11, -5.29] | -7.08 | -6.08 | 16 | 9.43 | -6.45 | 0.01 | no |
| legacy → develop | put_slice | text | 733.68 | 730.07 | -0.39 [-1.29, +0.43] | -0.00 | -1.08 | 10 | 3.61 | -0.39 | 0.02 | no |
| legacy → hint | put_slice | text | 733.68 | 712.20 | -2.63 [-3.87, +2.89] | -2.63 | -2.74 | 11 | 3.98 | -2.89 | 0.03 | no |
| develop → hint | put_slice | text | 730.07 | 712.20 | -2.28 [-2.91, +1.14] | -2.48 | -1.99 | 10 | 3.61 | -2.48 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-28T22:44:53Z to 2026-12-28T22:45:56Z, cpu3 100.00% busy, cpu7 3.11% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.92 | 42.12 | -16.98 [-18.30, -14.58] | -16.98 | -16.78 | 15 | 9.87 | -16.98 | 0.01 | yes |
| legacy → hint | put_slice | null | 50.92 | 40.18 | -21.22 [-22.46, -18.69] | -20.75 | -21.22 | 16 | 9.26 | -21.22 | 0.02 | yes |
| develop → hint | put_slice | null | 42.12 | 40.18 | -4.61 [-7.33, -2.88] | -4.50 | -4.61 | 14 | 11.35 | -4.60 | 0.02 | no |
| legacy → develop | put_slice | text | 738.06 | 725.99 | -2.30 [-3.49, -0.57] | -2.70 | -1.11 | 14 | 9.83 | -2.29 | 0.02 | no |
| legacy → hint | put_slice | text | 738.06 | 718.21 | -3.00 [-5.18, -1.24] | -1.40 | -4.05 | 14 | 10.15 | -2.77 | 0.02 | no |
| develop → hint | put_slice | text | 725.99 | 718.21 | -1.20 [-3.26, +1.42] | +0.61 | -3.42 | 11 | 7.35 | -1.20 | 0.02 | no |

### 119 control series 2 (quiet)

2026-12-28T22:49:34Z to 2026-12-28T22:50:39Z, cpu3 100.00% busy, cpu7 1.92% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.82 | 41.95 | -16.85 [-18.35, -15.37] | -16.62 | -17.48 | 16 | 7.39 | -16.84 | 0.02 | yes |
| legacy → hint | put_slice | null | 50.82 | 39.44 | -21.85 [-22.73, -21.11] | -21.39 | -22.65 | 15 | 9.90 | -22.11 | 0.01 | yes |
| develop → hint | put_slice | null | 41.95 | 39.44 | -5.99 [-7.94, -4.09] | -5.95 | -6.28 | 14 | 16.64 | -6.21 | 0.03 | no |
| legacy → develop | put_slice | text | 726.92 | 716.24 | -1.48 [-2.06, -1.11] | -1.34 | -1.68 | 15 | 3.13 | -1.47 | 0.02 | no |
| legacy → hint | put_slice | text | 726.92 | 702.01 | -3.29 [-3.96, -2.87] | -3.33 | -3.29 | 16 | 2.71 | -3.28 | 0.02 | yes |
| develop → hint | put_slice | text | 716.24 | 702.01 | -1.90 [-2.83, -1.55] | -2.06 | -1.90 | 16 | 2.19 | -1.89 | 0.02 | no |

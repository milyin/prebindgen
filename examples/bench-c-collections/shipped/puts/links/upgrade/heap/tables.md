# Paired 16-row writes with a heap array and the shipped control

A is 0.5.1 and B is develop. Positive means slower on B. Clears applies to one series.

## 106 source bytes

| ABI | Heap call | Control call | Wrapper | Writer | Writer mod 64 |
|---|---|---|---|---|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 | 16 |
| develop | 0x154d | 0x2231 | 0x74770 | 0x8a730 | 48 |

### 106 heap series 1 (busy sibling, excluded)

2026-12-28T21:38:57Z to 2026-12-28T21:39:35Z, cpu3 100.00% busy, cpu7 40.74% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 50.26 | 63.99 | +7.15 [+4.87, +23.40] | +6.66 | +8.60 | 13 | 19.48 | +8.67 | 21.43 | no |
| heap | put_slice | text | 911.05 | 932.21 | +2.06 [-0.84, +4.83] | +2.66 | +1.06 | 11 | 28.80 | +0.59 | 10.60 | no |

### 106 heap series 2 (quiet)

2026-12-28T21:47:32Z to 2026-12-28T21:48:10Z, cpu3 100.00% busy, cpu7 4.87% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 48.71 | 51.67 | +5.60 [+5.11, +7.10] | +5.84 | +5.35 | 16 | 4.76 | +5.60 | 0.01 | yes |
| heap | put_slice | text | 730.79 | 733.85 | +0.62 [-1.03, +2.01] | -0.26 | +0.73 | 10 | 10.82 | +0.62 | 0.01 | no |

### 106 heap series 3 (quiet)

2026-12-28T21:52:04Z to 2026-12-28T21:52:42Z, cpu3 100.00% busy, cpu7 6.22% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 49.54 | 52.20 | +6.41 [+4.43, +7.46] | +7.19 | +5.39 | 15 | 11.82 | +6.42 | 0.02 | no |
| heap | put_slice | text | 745.00 | 740.95 | -0.22 [-2.42, +2.55] | +0.82 | -1.51 | 9 | 11.59 | -0.22 | 0.01 | no |

### 106 control series 1 (busy sibling, excluded)

2026-12-28T21:44:55Z to 2026-12-28T21:45:31Z, cpu3 100.00% busy, cpu7 12.29% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| control | put_slice | null | 48.65 | 51.89 | +6.85 [+5.09, +8.14] | +6.80 | +7.10 | 15 | 25.19 | +6.84 | 0.02 | no |
| control | put_slice | text | 719.79 | 738.15 | +1.15 [+0.11, +3.91] | +0.79 | +1.87 | 12 | 12.41 | +1.16 | 0.02 | no |

### 106 control series 2 (quiet)

2026-12-28T21:48:20Z to 2026-12-28T21:48:57Z, cpu3 100.00% busy, cpu7 5.75% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| control | put_slice | null | 48.32 | 51.84 | +7.58 [+6.60, +11.39] | +6.57 | +8.69 | 15 | 23.88 | +7.57 | 0.02 | no |
| control | put_slice | text | 718.76 | 729.09 | +1.88 [-0.35, +3.20] | +0.60 | +2.18 | 11 | 16.50 | +1.90 | 0.01 | no |

### 106 control series 3 (quiet)

2026-12-28T21:52:47Z to 2026-12-28T21:53:25Z, cpu3 100.00% busy, cpu7 3.11% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| control | put_slice | null | 48.22 | 51.59 | +6.75 [+5.89, +7.20] | +6.99 | +6.36 | 16 | 5.67 | +6.78 | 0.01 | yes |
| control | put_slice | text | 716.76 | 719.63 | +0.95 [+0.25, +1.84] | +0.71 | +1.07 | 12 | 7.09 | +0.95 | 0.02 | no |

## 119 source bytes

| ABI | Heap call | Control call | Wrapper | Writer | Writer mod 64 |
|---|---|---|---|---|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 | 32 |
| develop | 0x154d | 0x2231 | 0x747c0 | 0x8a780 | 0 |

### 119 heap series 1 (quiet)

2026-12-28T21:45:41Z to 2026-12-28T21:46:23Z, cpu3 100.00% busy, cpu7 2.40% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 50.63 | 41.45 | -17.93 [-18.26, -17.09] | -17.93 | -17.77 | 15 | 11.63 | -17.92 | 0.03 | yes |
| heap | put_slice | text | 735.54 | 727.17 | -0.68 [-1.50, -0.52] | -0.81 | -0.59 | 15 | 3.99 | -0.81 | 0.01 | no |

### 119 heap series 2 (busy sibling, excluded)

2026-12-28T21:49:52Z to 2026-12-28T21:50:33Z, cpu3 100.00% busy, cpu7 10.81% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 52.47 | 43.76 | -16.80 [-19.06, -12.75] | -17.31 | -15.86 | 15 | 15.22 | -15.83 | 0.03 | yes |
| heap | put_slice | text | 769.77 | 756.55 | -0.86 [-4.05, +7.09] | -1.24 | -0.45 | 10 | 23.32 | -0.86 | 0.02 | no |

### 119 heap series 3 (quiet)

2026-12-28T21:53:30Z to 2026-12-28T21:54:12Z, cpu3 100.00% busy, cpu7 2.83% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| heap | put_slice | null | 50.63 | 41.82 | -17.91 [-19.89, -16.72] | -17.20 | -18.70 | 16 | 17.25 | -17.49 | 0.02 | yes |
| heap | put_slice | text | 731.91 | 728.93 | -0.79 [-2.28, +0.05] | -2.09 | -0.23 | 12 | 6.25 | -0.79 | 0.01 | no |

### 119 control series 1 (quiet)

2026-12-28T21:46:28Z to 2026-12-28T21:47:12Z, cpu3 100.00% busy, cpu7 5.25% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| control | put_slice | null | 51.90 | 42.70 | -17.21 [-18.32, -14.48] | -15.82 | -17.75 | 16 | 8.23 | -17.21 | 0.02 | yes |
| control | put_slice | text | 747.07 | 739.14 | -0.61 [-2.39, +0.10] | -1.30 | -0.57 | 11 | 9.56 | -0.76 | 0.03 | no |

### 119 control series 2 (quiet)

2026-12-28T21:50:48Z to 2026-12-28T21:51:30Z, cpu3 100.00% busy, cpu7 3.78% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| control | put_slice | null | 51.30 | 42.72 | -18.05 [-19.00, -16.28] | -17.39 | -18.51 | 16 | 5.26 | -18.05 | 0.02 | yes |
| control | put_slice | text | 732.23 | 729.21 | -1.01 [-2.33, -0.08] | -0.84 | -1.26 | 12 | 7.54 | -0.85 | 0.02 | no |

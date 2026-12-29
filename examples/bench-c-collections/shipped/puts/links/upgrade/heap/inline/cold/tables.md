# Paired 16-row writes with panic cleanup in a cold helper

Positive means slower on the right. Clears applies to one series.

## 106 source bytes

| Build | Heap call | Control call | Entry (bytes) | Success instructions | Stack bytes | Writer call | Writer (mod 64) |
|---|---|---|---|---:|---:|---|---|
| legacy | 0x157d | 0x24d3 | 0x14550 (196) | 11 | 40 | +0x1c | 0x14b10 (16) |
| develop | 0x154d | 0x2231 | 0x74770 (315) | 14 | 72 | +0x18 | 0x8a730 (48) |
| cold | 0x154d | 0x2231 | 0x67750 (163) | 10 | 56 | +0x14 | 0x7ccb0 (48) |

Loaded legacy SHA-256 `bce6f05b94d79947413920a18db384a29bebf349903543e3546bea93b307f31b`

Loaded develop SHA-256 `81aa5e85628e717a05a35c226d044ba6d91b9161da7e2dcb0129192dcfc00c32`

Loaded cold SHA-256 `f45d05159334aaf028404257290dbf3557ad1cb65049c2cb1d2420aedf612604`

### 106 heap series 1 (busy sibling, excluded)

2026-12-29T12:51:07Z to 2026-12-29T12:52:04Z, cpu3 100.00% busy, cpu7 64.38% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 80.57 | 99.90 | +14.65 [+9.63, +34.75] | +15.48 | +14.65 | 16 | 44.31 | +13.70 | 46.17 | no |
| legacy → cold | put_slice | null | 80.57 | 97.77 | +11.02 [+4.10, +36.51] | +17.29 | +7.26 | 14 | 29.11 | +14.04 | 30.74 | no |
| develop → cold | put_slice | null | 99.90 | 97.77 | -2.04 [-23.31, +2.36] | +1.59 | -4.22 | 10 | 53.26 | +1.35 | 43.81 | no |
| legacy → develop | put_slice | text | 1306.37 | 1346.95 | +3.17 [-1.77, +16.26] | +2.78 | +4.93 | 11 | 81.88 | +2.12 | 41.70 | no |
| legacy → cold | put_slice | text | 1306.37 | 1279.29 | +1.18 [-5.71, +7.98] | -1.44 | +5.66 | 8 | 80.93 | +1.24 | 46.14 | no |
| develop → cold | put_slice | text | 1346.95 | 1279.29 | -1.57 [-20.60, +10.93] | -1.57 | -1.28 | 8 | 85.18 | -0.71 | 42.76 | no |

### 106 heap series 2 (busy sibling, excluded)

2026-12-29T12:52:54Z to 2026-12-29T12:53:53Z, cpu3 100.00% busy, cpu7 64.20% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 73.46 | 87.40 | +9.91 [+5.79, +18.73] | +15.24 | +6.61 | 15 | 44.75 | +11.23 | 22.29 | no |
| legacy → cold | put_slice | null | 73.46 | 93.84 | +15.26 [+10.24, +26.63] | +13.05 | +16.67 | 15 | 31.27 | +16.61 | 23.24 | no |
| develop → cold | put_slice | null | 87.40 | 93.84 | +2.81 [-5.43, +10.54] | -1.69 | +9.73 | 10 | 37.42 | +5.38 | 23.24 | no |
| legacy → develop | put_slice | text | 1153.09 | 1234.44 | +0.08 [-10.14, +13.13] | -2.84 | +5.54 | 8 | 58.73 | +0.34 | 25.22 | no |
| legacy → cold | put_slice | text | 1153.09 | 1230.49 | -0.13 [-6.33, +2.90] | -0.48 | +0.83 | 8 | 50.87 | -0.05 | 28.25 | no |
| develop → cold | put_slice | text | 1234.44 | 1230.49 | -0.04 [-7.28, +5.28] | +0.33 | -4.27 | 8 | 59.01 | -1.39 | 30.59 | no |

### 106 heap series 3 (busy sibling, excluded)

2026-12-29T12:55:43Z to 2026-12-29T12:56:42Z, cpu3 100.00% busy, cpu7 65.96% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 71.04 | 86.63 | +18.67 [+7.48, +31.00] | +25.49 | +10.38 | 14 | 74.40 | +12.75 | 37.31 | no |
| legacy → cold | put_slice | null | 71.04 | 88.59 | +19.72 [+3.19, +32.85] | +33.09 | +4.99 | 13 | 43.70 | +12.61 | 39.51 | no |
| develop → cold | put_slice | null | 86.63 | 88.59 | +1.21 [-2.96, +4.11] | +1.01 | +1.90 | 10 | 71.55 | +1.93 | 52.05 | no |
| legacy → develop | put_slice | text | 1322.45 | 1207.67 | +3.30 [-2.54, +10.97] | +6.82 | -0.44 | 11 | 60.92 | -1.95 | 58.32 | no |
| legacy → cold | put_slice | text | 1322.45 | 1259.85 | -4.21 [-11.87, +3.98] | -2.60 | -5.85 | 10 | 48.28 | -2.12 | 44.00 | no |
| develop → cold | put_slice | text | 1207.67 | 1259.85 | -5.56 [-15.81, +1.70] | -10.08 | -5.56 | 11 | 41.02 | -0.10 | 47.05 | no |

### 106 heap series 4 (quiet)

2026-12-29T12:59:28Z to 2026-12-29T13:00:26Z, cpu3 100.00% busy, cpu7 1.50% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.96 | 51.81 | +5.63 [+4.53, +6.59] | +6.24 | +5.15 | 15 | 3.88 | +5.64 | 0.02 | yes |
| legacy → cold | put_slice | null | 48.96 | 53.06 | +8.03 [+7.12, +9.35] | +7.81 | +9.24 | 15 | 5.28 | +7.83 | 0.02 | yes |
| develop → cold | put_slice | null | 51.81 | 53.06 | +2.48 [+0.72, +3.71] | +1.35 | +3.47 | 15 | 6.83 | +2.48 | 0.02 | no |
| legacy → develop | put_slice | text | 730.13 | 730.38 | +0.42 [-0.30, +1.25] | +1.32 | +0.21 | 10 | 7.57 | +0.43 | 0.02 | no |
| legacy → cold | put_slice | text | 730.13 | 724.61 | -0.29 [-1.04, +3.06] | +2.09 | -0.78 | 9 | 9.18 | -0.29 | 0.01 | no |
| develop → cold | put_slice | text | 730.38 | 724.61 | -0.64 [-1.27, +2.13] | +0.59 | -0.87 | 11 | 8.71 | -0.63 | 0.01 | no |

### 106 heap series 5 (busy sibling, excluded)

2026-12-29T13:04:52Z to 2026-12-29T13:05:50Z, cpu3 100.00% busy, cpu7 22.45% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.49 | 52.65 | +6.42 [+4.24, +11.77] | +5.45 | +6.51 | 14 | 36.40 | +6.69 | 0.63 | no |
| legacy → cold | put_slice | null | 49.49 | 53.22 | +7.93 [+6.22, +8.94] | +7.29 | +8.29 | 14 | 36.30 | +7.91 | 6.37 | no |
| develop → cold | put_slice | null | 52.65 | 53.22 | +1.50 [-3.76, +2.33] | +2.08 | -1.05 | 9 | 43.43 | +0.49 | 1.95 | no |
| legacy → develop | put_slice | text | 739.61 | 750.59 | +0.43 [-4.41, +2.30] | -1.56 | +1.28 | 9 | 23.00 | +1.34 | 0.85 | no |
| legacy → cold | put_slice | text | 739.61 | 749.61 | -0.54 [-9.72, +1.92] | -2.30 | -0.13 | 9 | 23.00 | -0.16 | 2.92 | no |
| develop → cold | put_slice | text | 750.59 | 749.61 | -0.94 [-5.65, +0.35] | -0.94 | -0.70 | 12 | 36.39 | -0.93 | 0.77 | no |

### 106 heap series 6 (quiet)

2026-12-29T13:06:15Z to 2026-12-29T13:07:12Z, cpu3 100.00% busy, cpu7 6.53% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.67 | 51.98 | +4.78 [+4.44, +5.43] | +4.90 | +4.67 | 14 | 3.53 | +4.76 | 0.02 | yes |
| legacy → cold | put_slice | null | 49.67 | 53.28 | +7.06 [+5.90, +8.11] | +6.88 | +7.06 | 14 | 17.73 | +7.26 | 0.02 | no |
| develop → cold | put_slice | null | 51.98 | 53.28 | +2.28 [+1.54, +3.45] | +2.56 | +2.28 | 15 | 7.03 | +2.29 | 0.01 | no |
| legacy → develop | put_slice | text | 732.91 | 739.19 | +0.63 [-0.16, +2.20] | +1.02 | +0.63 | 11 | 17.96 | +0.64 | 0.02 | no |
| legacy → cold | put_slice | text | 732.91 | 735.29 | +0.28 [-0.98, +1.63] | +0.55 | +0.28 | 10 | 14.24 | +0.27 | 0.02 | no |
| develop → cold | put_slice | text | 739.19 | 735.29 | -0.33 [-2.41, +0.35] | -0.77 | -0.33 | 10 | 8.74 | -0.33 | 0.01 | no |

### 106 control series 1 (quiet)

2026-12-29T13:00:31Z to 2026-12-29T13:01:28Z, cpu3 100.00% busy, cpu7 2.52% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.40 | 51.70 | +6.68 [+6.07, +7.27] | +6.85 | +6.68 | 16 | 6.24 | +6.68 | 0.01 | yes |
| legacy → cold | put_slice | null | 48.40 | 53.01 | +9.33 [+8.82, +9.89] | +9.58 | +9.23 | 16 | 4.87 | +9.32 | 0.03 | yes |
| develop → cold | put_slice | null | 51.70 | 53.01 | +2.32 [+1.89, +2.61] | +2.17 | +2.38 | 15 | 6.25 | +2.33 | 0.03 | no |
| legacy → develop | put_slice | text | 719.28 | 723.31 | +0.95 [-0.99, +1.42] | +1.31 | -1.08 | 10 | 8.94 | +0.96 | 0.01 | no |
| legacy → cold | put_slice | text | 719.28 | 723.68 | +0.71 [-1.53, +1.45] | +0.88 | +0.58 | 10 | 7.55 | +0.71 | 0.01 | no |
| develop → cold | put_slice | text | 723.31 | 723.68 | -0.46 [-0.70, +1.23] | -0.55 | -0.33 | 10 | 6.55 | -0.46 | 0.02 | no |

### 106 control series 2 (busy sibling, excluded)

2026-12-29T13:08:27Z to 2026-12-29T13:09:24Z, cpu3 100.00% busy, cpu7 31.34% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.75 | 52.53 | +5.93 [+5.29, +8.46] | +6.23 | +5.86 | 13 | 9.64 | +5.92 | 0.01 | no |
| legacy → cold | put_slice | null | 49.75 | 53.87 | +9.51 [+7.68, +12.21] | +10.05 | +9.33 | 15 | 13.83 | +9.52 | 0.03 | no |
| develop → cold | put_slice | null | 52.53 | 53.87 | +2.31 [+0.98, +4.66] | +2.70 | +2.16 | 14 | 15.89 | +2.31 | 0.01 | no |
| legacy → develop | put_slice | text | 736.24 | 785.68 | +2.86 [+0.96, +13.82] | +9.29 | +0.82 | 13 | 44.05 | +2.86 | 0.03 | no |
| legacy → cold | put_slice | text | 736.24 | 749.82 | +0.36 [-4.16, +6.18] | +3.55 | -2.85 | 8 | 39.16 | +0.36 | 0.03 | no |
| develop → cold | put_slice | text | 785.68 | 749.82 | -2.48 [-12.71, -0.34] | -4.23 | -2.48 | 13 | 38.10 | -2.47 | 0.03 | no |

### 106 control series 3 (busy sibling, excluded)

2026-12-29T13:09:29Z to 2026-12-29T13:10:28Z, cpu3 100.00% busy, cpu7 65.93% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 96.17 | 105.53 | +8.57 [+0.21, +22.87] | +10.35 | +4.10 | 13 | 56.03 | +14.45 | 45.86 | no |
| legacy → cold | put_slice | null | 96.17 | 112.10 | +9.80 [+2.29, +25.41] | +10.72 | +7.86 | 13 | 35.56 | +14.22 | 44.36 | no |
| develop → cold | put_slice | null | 105.53 | 112.10 | +2.12 [-8.85, +14.36] | -0.34 | +7.37 | 10 | 59.27 | +0.49 | 48.91 | no |
| legacy → develop | put_slice | text | 1666.89 | 1531.74 | +0.49 [-16.90, +7.80] | -8.43 | +5.77 | 8 | 48.14 | +2.19 | 50.23 | no |
| legacy → cold | put_slice | text | 1666.89 | 1524.40 | -4.04 [-14.25, -0.18] | -9.21 | -0.92 | 12 | 47.33 | -0.85 | 50.09 | no |
| develop → cold | put_slice | text | 1531.74 | 1524.40 | -2.36 [-8.59, +0.46] | -1.34 | -5.29 | 12 | 45.92 | -2.36 | 47.38 | no |

### 106 control series 4 (busy sibling, excluded)

2026-12-29T13:14:13Z to 2026-12-29T13:15:12Z, cpu3 100.00% busy, cpu7 71.61% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 74.27 | 87.48 | +17.36 [+13.23, +19.60] | +17.42 | +17.34 | 15 | 67.04 | +17.36 | 0.14 | no |
| legacy → cold | put_slice | null | 74.27 | 85.92 | +15.55 [+7.64, +17.50] | +15.63 | +15.26 | 15 | 35.29 | +14.85 | 0.15 | no |
| develop → cold | put_slice | null | 87.48 | 85.92 | -0.39 [-3.75, +0.85] | -0.52 | -0.39 | 9 | 64.78 | -1.19 | 0.13 | no |
| legacy → develop | put_slice | text | 1211.75 | 1179.12 | +0.43 [-7.17, +4.03] | +1.03 | -1.63 | 9 | 40.37 | +0.44 | 0.31 | no |
| legacy → cold | put_slice | text | 1211.75 | 1185.40 | -3.93 [-8.43, +1.23] | -0.01 | -5.27 | 11 | 30.80 | -3.94 | 0.16 | no |
| develop → cold | put_slice | text | 1179.12 | 1185.40 | +0.66 [-3.68, +3.30] | +3.07 | -4.50 | 9 | 40.94 | +0.54 | 0.19 | no |

### 106 control series 5 (quiet)

2026-12-29T13:16:17Z to 2026-12-29T13:17:14Z, cpu3 100.00% busy, cpu7 2.14% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.14 | 51.95 | +7.80 [+7.36, +8.37] | +7.76 | +8.05 | 16 | 3.45 | +7.71 | 0.01 | yes |
| legacy → cold | put_slice | null | 48.14 | 52.73 | +9.29 [+8.81, +9.97] | +9.25 | +9.37 | 16 | 3.32 | +9.29 | 0.01 | yes |
| develop → cold | put_slice | null | 51.95 | 52.73 | +1.43 [+0.74, +1.80] | +0.93 | +1.52 | 13 | 3.38 | +1.52 | 0.01 | no |
| legacy → develop | put_slice | text | 717.77 | 724.02 | +0.09 [-1.05, +1.16] | +0.33 | -0.45 | 9 | 13.21 | +0.32 | 0.02 | no |
| legacy → cold | put_slice | text | 717.77 | 717.74 | -0.07 [-1.37, +0.30] | -0.07 | -0.46 | 9 | 9.81 | -0.03 | 0.02 | no |
| develop → cold | put_slice | text | 724.02 | 717.74 | -0.58 [-1.21, +0.07] | -0.45 | -0.58 | 11 | 5.23 | -0.58 | 0.02 | no |

## 119 source bytes

| Build | Heap call | Control call | Entry (bytes) | Success instructions | Stack bytes | Writer call | Writer (mod 64) |
|---|---|---|---|---:|---:|---|---|
| legacy | 0x157d | 0x24d3 | 0x14560 (196) | 11 | 40 | +0x1c | 0x14b20 (32) |
| develop | 0x154d | 0x2231 | 0x747c0 (315) | 14 | 72 | +0x18 | 0x8a780 (0) |
| cold | 0x154d | 0x2231 | 0x677a0 (163) | 10 | 56 | +0x14 | 0x7cd00 (0) |

Loaded legacy SHA-256 `a6a785e7af01c08b2ebac575f2e4e6907c1572ad276c56e46fd05ea5b34d16d1`

Loaded develop SHA-256 `7d4d70e2b1ee3a083398434c4b90452d86afbac576e2ae8349e65e0bda39996e`

Loaded cold SHA-256 `9fa199b518da120c7d62bafe9ad47e23721858878da8282b214014dd2151b51c`

### 119 heap series 1 (quiet)

2026-12-29T13:02:23Z to 2026-12-29T13:03:27Z, cpu3 100.00% busy, cpu7 2.52% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.99 | 42.06 | -17.93 [-18.66, -17.25] | -17.96 | -17.82 | 16 | 6.38 | -17.92 | 0.02 | yes |
| legacy → cold | put_slice | null | 50.99 | 42.32 | -17.36 [-19.03, -15.56] | -18.11 | -16.85 | 16 | 14.18 | -17.37 | 0.02 | yes |
| develop → cold | put_slice | null | 42.06 | 42.32 | +0.06 [-0.41, +2.99] | -0.08 | +2.34 | 10 | 8.26 | +0.07 | 0.01 | no |
| legacy → develop | put_slice | text | 740.21 | 737.33 | -0.48 [-1.14, +0.48] | -0.48 | -0.48 | 10 | 4.00 | -0.47 | 0.02 | no |
| legacy → cold | put_slice | text | 740.21 | 736.55 | -0.35 [-0.98, +0.38] | -0.22 | -0.46 | 11 | 4.39 | -0.34 | 0.01 | no |
| develop → cold | put_slice | text | 737.33 | 736.55 | +0.36 [-0.66, +0.97] | +0.47 | -0.17 | 10 | 3.47 | +0.35 | 0.02 | no |

### 119 heap series 2 (busy sibling, excluded)

2026-12-29T13:17:19Z to 2026-12-29T13:18:24Z, cpu3 100.00% busy, cpu7 10.25% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.73 | 43.00 | -17.11 [-18.23, -15.81] | -16.44 | -17.72 | 15 | 58.26 | -17.10 | 0.02 | no |
| legacy → cold | put_slice | null | 51.73 | 42.80 | -17.73 [-18.42, -15.80] | -17.18 | -17.73 | 15 | 56.91 | -17.73 | 0.01 | no |
| develop → cold | put_slice | null | 43.00 | 42.80 | +0.26 [-2.59, +1.04] | +0.30 | -0.07 | 9 | 56.11 | +0.27 | 0.02 | no |
| legacy → develop | put_slice | text | 748.66 | 745.57 | -0.26 [-2.78, +0.79] | +0.13 | -2.57 | 10 | 21.93 | -0.44 | 0.03 | no |
| legacy → cold | put_slice | text | 748.66 | 746.18 | +0.04 [-7.10, +1.36] | +1.23 | -4.02 | 8 | 17.72 | +0.04 | 0.01 | no |
| develop → cold | put_slice | text | 745.57 | 746.18 | -0.05 [-1.66, +1.17] | +0.91 | -0.78 | 8 | 22.58 | +0.28 | 0.01 | no |

### 119 heap series 3 (busy sibling, excluded)

2026-12-29T13:21:49Z to 2026-12-29T13:22:52Z, cpu3 100.00% busy, cpu7 58.03% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 72.73 | 73.00 | -10.55 [-15.30, +3.32] | -11.56 | -6.26 | 9 | 31.09 | -13.08 | 26.56 | no |
| legacy → cold | put_slice | null | 72.73 | 69.18 | -10.06 [-18.14, -2.86] | -4.49 | -12.06 | 13 | 30.42 | -12.58 | 21.29 | no |
| develop → cold | put_slice | null | 73.00 | 69.18 | -2.95 [-7.62, +3.69] | +2.13 | -6.37 | 9 | 45.91 | -0.59 | 31.27 | no |
| legacy → develop | put_slice | text | 1185.85 | 1244.76 | +2.74 [-1.32, +9.28] | +3.29 | +2.74 | 10 | 49.02 | +1.69 | 24.00 | no |
| legacy → cold | put_slice | text | 1185.85 | 1055.48 | -1.28 [-7.93, +8.69] | -0.11 | -2.30 | 9 | 48.13 | -1.29 | 24.10 | no |
| develop → cold | put_slice | text | 1244.76 | 1055.48 | -3.73 [-11.66, -0.89] | -3.73 | -5.52 | 12 | 55.31 | -2.93 | 28.53 | no |

### 119 heap series 4 (busy sibling, excluded)

2026-12-29T13:29:07Z to 2026-12-29T13:30:04Z, cpu3 100.00% busy, cpu7 56.79% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 65.41 | 59.51 | -10.17 [-14.37, -7.40] | -12.96 | -9.22 | 14 | 30.12 | -10.17 | 0.13 | no |
| legacy → cold | put_slice | null | 65.41 | 57.71 | -12.86 [-16.07, -4.07] | -9.73 | -12.86 | 12 | 38.18 | -12.90 | 0.14 | no |
| develop → cold | put_slice | null | 59.51 | 57.71 | -1.33 [-6.41, +2.80] | +3.39 | -3.47 | 8 | 38.39 | -1.34 | 0.12 | no |
| legacy → develop | put_slice | text | 1051.11 | 953.99 | -1.51 [-11.91, +3.19] | -1.51 | -2.12 | 8 | 48.15 | -1.50 | 0.12 | no |
| legacy → cold | put_slice | text | 1051.11 | 897.05 | +0.46 [-17.03, +5.17] | +3.08 | -9.03 | 8 | 55.47 | +0.53 | 0.04 | no |
| develop → cold | put_slice | text | 953.99 | 897.05 | +1.04 [-7.83, +10.17] | +1.04 | +1.73 | 9 | 54.59 | +1.12 | 0.08 | no |

### 119 heap series 5 (quiet)

2026-12-29T13:30:59Z to 2026-12-29T13:32:06Z, cpu3 100.00% busy, cpu7 6.63% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.21 | 42.19 | -17.99 [-22.05, -17.08] | -17.39 | -18.21 | 15 | 13.65 | -17.99 | 0.01 | yes |
| legacy → cold | put_slice | null | 51.21 | 42.57 | -18.64 [-20.12, -16.29] | -19.22 | -17.50 | 16 | 27.31 | -18.64 | 0.03 | no |
| develop → cold | put_slice | null | 42.19 | 42.57 | +0.34 [-1.08, +2.56] | +0.34 | +0.43 | 9 | 13.62 | +0.35 | 0.03 | no |
| legacy → develop | put_slice | text | 749.37 | 751.50 | +0.83 [-0.28, +11.23] | +1.59 | +0.11 | 10 | 20.50 | +0.83 | 0.02 | no |
| legacy → cold | put_slice | text | 749.37 | 750.07 | +0.86 [-1.53, +5.93] | +0.86 | +0.75 | 10 | 8.72 | +0.86 | 0.02 | no |
| develop → cold | put_slice | text | 751.50 | 750.07 | -0.21 [-5.40, +1.54] | +0.26 | -1.24 | 9 | 25.53 | -0.94 | 0.03 | no |

### 119 control series 1 (quiet)

2026-12-29T13:03:43Z to 2026-12-29T13:04:47Z, cpu3 100.00% busy, cpu7 5.86% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.03 | 42.33 | -15.82 [-18.24, -12.76] | -16.88 | -14.89 | 15 | 12.61 | -16.78 | 0.01 | yes |
| legacy → cold | put_slice | null | 51.03 | 42.44 | -17.42 [-18.42, -14.23] | -17.56 | -16.44 | 15 | 8.20 | -17.42 | 0.01 | yes |
| develop → cold | put_slice | null | 42.33 | 42.44 | -1.11 [-5.43, +0.48] | -0.42 | -1.40 | 10 | 16.00 | -1.12 | 0.02 | no |
| legacy → develop | put_slice | text | 738.93 | 747.67 | +0.84 [-1.29, +3.49] | -0.36 | +3.57 | 9 | 13.31 | +0.86 | 0.02 | no |
| legacy → cold | put_slice | text | 738.93 | 741.91 | +0.28 [-1.48, +2.22] | +0.28 | +1.01 | 9 | 13.32 | +0.28 | 0.03 | no |
| develop → cold | put_slice | text | 747.67 | 741.91 | +0.64 [-4.81, +2.95] | +0.64 | -0.88 | 8 | 22.67 | +0.65 | 0.02 | no |

### 119 control series 2 (quiet)

2026-12-29T13:32:11Z to 2026-12-29T13:33:15Z, cpu3 100.00% busy, cpu7 3.98% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.26 | 41.99 | -18.30 [-19.12, -17.01] | -18.30 | -17.80 | 16 | 7.54 | -18.31 | 0.02 | yes |
| legacy → cold | put_slice | null | 51.26 | 42.01 | -18.35 [-19.16, -16.99] | -18.22 | -18.45 | 16 | 7.87 | -18.36 | 0.02 | yes |
| develop → cold | put_slice | null | 41.99 | 42.01 | +0.19 [-0.66, +0.74] | +0.23 | +0.15 | 10 | 8.30 | +0.19 | 0.02 | no |
| legacy → develop | put_slice | text | 741.94 | 731.46 | -1.58 [-4.10, -0.86] | -1.25 | -1.86 | 13 | 15.66 | -1.58 | 0.03 | no |
| legacy → cold | put_slice | text | 741.94 | 744.23 | +0.34 [-1.15, +4.50] | -0.85 | +0.86 | 8 | 23.51 | +0.34 | 0.02 | no |
| develop → cold | put_slice | text | 731.46 | 744.23 | +2.35 [+0.94, +8.73] | +1.64 | +2.89 | 14 | 23.72 | +2.35 | 0.03 | no |

## Both quiet series

| Source bytes | Caller | Label | Pair | First | Second | Result |
|---:|---|---|---|---|---|---|
| 106 | heap | null | legacy → develop | loss | loss | loss |
| 106 | heap | null | legacy → cold | loss | inconclusive | inconclusive |
| 106 | heap | null | develop → cold | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | legacy → cold | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | develop → cold | inconclusive | inconclusive | inconclusive |
| 106 | control | null | legacy → develop | loss | loss | loss |
| 106 | control | null | legacy → cold | loss | loss | loss |
| 106 | control | null | develop → cold | inconclusive | inconclusive | inconclusive |
| 106 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | control | text | legacy → cold | inconclusive | inconclusive | inconclusive |
| 106 | control | text | develop → cold | inconclusive | inconclusive | inconclusive |
| 119 | heap | null | legacy → develop | gain | gain | gain |
| 119 | heap | null | legacy → cold | gain | inconclusive | inconclusive |
| 119 | heap | null | develop → cold | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | legacy → cold | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | develop → cold | inconclusive | inconclusive | inconclusive |
| 119 | control | null | legacy → develop | gain | gain | gain |
| 119 | control | null | legacy → cold | gain | gain | gain |
| 119 | control | null | develop → cold | inconclusive | inconclusive | inconclusive |
| 119 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | control | text | legacy → cold | inconclusive | inconclusive | inconclusive |
| 119 | control | text | develop → cold | inconclusive | inconclusive | inconclusive |

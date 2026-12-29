# Repeated transfers and batch dispatch

Positive means slower on trial. Clears applies to one attempt.

## 106 source bytes

| Build | C take | Rust take | C batch | Rust batch | Loaded SHA-256 |
|---|---|---|---|---|---|
| legacy | 0x14390 | 0x14f40 | 0x13930 | 0x15060 | 0616f5474a384441f17e3218e9c4721b6e6c02399b27f3c430f397a2cdd98cd3 |
| develop | 0x74600 | 0x8ab60 | 0x73b10 | 0x8ac80 | 51ff1aab81f89ec9ae2ed3def40c9f9bac157c60eedbedb9ced28a83424e897e |
| trial | 0x745e0 | 0x8aab0 | 0x73af0 | 0x8abd0 | c7e4e375f9af3baa93b87a314f78790cb66c4eb547db1d2166a257ec0f3057d5 |

### take attempt 1 (excluded)

2026-12-29T19:44:17Z to 2026-12-29T19:45:11Z, cpu3 100.00% busy, cpu7 22.36% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 14.47 | 14.12 | -2.32 [-4.95, +0.35] | -1.18 | -4.98 | 11 | 18.20 | -2.33 | 0.03 | no |
| develop → trial | put_by_take | null | 14.17 | 14.12 | -0.22 [-7.55, +1.67] | -0.07 | -4.24 | 9 | 25.71 | -0.22 | 0.03 | no |
| legacy → trial | put_by_take | text | 45.89 | 35.72 | -20.46 [-30.18, -7.70] | -26.48 | -7.03 | 14 | 32.35 | -21.59 | 0.08 | no |
| develop → trial | put_by_take | text | 33.14 | 35.72 | +5.66 [+3.15, +13.02] | +4.28 | +10.84 | 15 | 32.25 | +5.66 | 0.05 | no |

### take attempt 2 (excluded)

2026-12-29T19:47:29Z to 2026-12-29T19:48:22Z, cpu3 100.00% busy, cpu7 32.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 14.28 | 13.97 | +0.60 [-4.68, +3.44] | +0.60 | -1.47 | 9 | 18.53 | +0.61 | 0.01 | no |
| develop → trial | put_by_take | null | 13.89 | 13.97 | +3.11 [-0.35, +5.34] | +3.11 | +2.53 | 10 | 8.14 | +3.11 | 0.01 | no |
| legacy → trial | put_by_take | text | 43.53 | 33.09 | -24.44 [-25.31, -20.28] | -24.51 | -20.50 | 16 | 12.81 | -24.44 | 0.01 | yes |
| develop → trial | put_by_take | text | 32.29 | 33.09 | +1.14 [-3.03, +3.95] | -3.68 | +4.14 | 10 | 18.29 | +0.96 | 0.01 | no |

### take attempt 3 (quiet)

2026-12-29T19:48:37Z to 2026-12-29T19:49:29Z, cpu3 100.00% busy, cpu7 6.03% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 13.88 | 13.82 | -0.81 [-2.36, +0.32] | -1.30 | +0.09 | 10 | 8.02 | -0.81 | 0.01 | no |
| develop → trial | put_by_take | null | 13.71 | 13.82 | +0.45 [-1.04, +1.58] | -0.38 | +1.11 | 9 | 6.57 | +0.45 | 0.01 | no |
| legacy → trial | put_by_take | text | 42.86 | 32.80 | -23.56 [-24.71, -20.43] | -24.67 | -21.76 | 16 | 10.09 | -23.56 | 0.01 | yes |
| develop → trial | put_by_take | text | 31.20 | 32.80 | +4.17 [+2.57, +4.99] | +4.17 | +3.80 | 14 | 10.33 | +4.18 | 0.02 | no |

### take attempt 4 (quiet)

2026-12-29T19:50:45Z to 2026-12-29T19:51:36Z, cpu3 100.00% busy, cpu7 2.26% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 13.54 | 13.38 | -1.85 [-2.44, -0.33] | -1.22 | -1.85 | 13 | 7.27 | -1.84 | 0.01 | no |
| develop → trial | put_by_take | null | 13.38 | 13.38 | +0.54 [-0.45, +1.16] | +0.90 | +0.34 | 11 | 4.27 | +0.54 | 0.01 | no |
| legacy → trial | put_by_take | text | 42.04 | 31.76 | -24.08 [-25.92, -23.47] | -24.11 | -24.08 | 15 | 6.64 | -24.07 | 0.01 | yes |
| develop → trial | put_by_take | text | 30.59 | 31.76 | +4.24 [+1.80, +4.93] | +4.67 | +3.83 | 14 | 15.40 | +4.25 | 0.01 | no |

### ids attempt 1 (quiet)

2026-12-29T19:52:52Z to 2026-12-29T19:53:43Z, cpu3 100.00% busy, cpu7 6.65% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 8.73 | 6.95 | -20.34 [-21.32, -16.27] | -20.49 | -20.17 | 14 | 20.03 | -20.35 | 0.01 | yes |
| develop → trial | callback_vec | null | 6.98 | 6.95 | -0.03 [-2.45, +5.16] | -0.03 | -0.67 | 9 | 43.41 | -0.02 | 0.01 | no |
| legacy → trial | callback_vec | text | 8.76 | 6.96 | -19.32 [-20.55, -17.08] | -17.55 | -20.12 | 15 | 11.95 | -19.34 | 0.03 | yes |
| develop → trial | callback_vec | text | 6.96 | 6.96 | +0.47 [-0.55, +3.41] | +1.85 | -0.28 | 8 | 23.84 | +0.47 | 0.01 | no |

### ids attempt 2 (excluded)

2026-12-29T19:54:59Z to 2026-12-29T19:55:57Z, cpu3 100.00% busy, cpu7 76.96% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 18.21 | 14.59 | -20.83 [-31.85, -3.70] | -7.72 | -26.81 | 12 | 68.47 | -14.01 | 61.34 | no |
| develop → trial | callback_vec | null | 16.99 | 14.59 | -7.51 [-22.57, +5.67] | -2.92 | -17.14 | 10 | 83.25 | -1.23 | 61.21 | no |
| legacy → trial | callback_vec | text | 18.22 | 18.20 | -15.46 [-29.32, +6.26] | -16.33 | -15.46 | 11 | 41.76 | -14.03 | 61.56 | no |
| develop → trial | callback_vec | text | 17.29 | 18.20 | -9.39 [-23.77, +10.05] | -10.65 | -5.68 | 10 | 48.47 | -0.98 | 65.49 | no |

### ids attempt 3 (excluded)

2026-12-29T20:05:52Z to 2026-12-29T20:06:45Z, cpu3 100.00% busy, cpu7 16.02% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 9.24 | 7.29 | -20.87 [-23.67, -8.81] | -20.87 | -15.73 | 16 | 34.07 | -20.87 | 0.01 | no |
| develop → trial | callback_vec | null | 7.35 | 7.29 | +0.02 [-2.33, +10.44] | -1.48 | +11.90 | 8 | 42.62 | +0.02 | 0.01 | no |
| legacy → trial | callback_vec | text | 9.04 | 7.22 | -20.42 [-22.07, -19.25] | -21.99 | -19.66 | 16 | 17.24 | -20.42 | 0.01 | yes |
| develop → trial | callback_vec | text | 7.18 | 7.22 | +0.65 [-0.80, +3.09] | +0.65 | +0.74 | 11 | 17.24 | +1.10 | 0.01 | no |

### ids attempt 4 (excluded)

2026-12-29T20:07:50Z to 2026-12-29T20:08:43Z, cpu3 100.00% busy, cpu7 27.42% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 9.13 | 7.42 | -20.41 [-25.11, -19.23] | -20.90 | -19.89 | 16 | 34.65 | -20.41 | 2.09 | no |
| develop → trial | callback_vec | null | 7.34 | 7.42 | -1.32 [-6.64, +3.09] | -2.61 | +2.86 | 9 | 22.04 | -1.32 | 0.03 | no |
| legacy → trial | callback_vec | text | 9.07 | 7.34 | -18.87 [-21.92, -14.14] | -20.06 | -18.20 | 14 | 33.90 | -18.87 | 0.02 | no |
| develop → trial | callback_vec | text | 7.32 | 7.34 | +0.72 [-2.38, +4.79] | +0.65 | +1.98 | 10 | 28.17 | +0.70 | 0.03 | no |

### ids attempt 5 (excluded)

2026-12-29T20:11:03Z to 2026-12-29T20:11:57Z, cpu3 100.00% busy, cpu7 16.59% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 9.47 | 7.40 | -22.22 [-26.80, -19.08] | -23.54 | -20.51 | 16 | 26.18 | -20.50 | 0.01 | no |
| develop → trial | callback_vec | null | 7.31 | 7.40 | -2.55 [-14.00, +4.34] | -4.23 | -2.12 | 9 | 46.82 | -2.55 | 0.01 | no |
| legacy → trial | callback_vec | text | 9.06 | 7.76 | -15.54 [-20.77, -6.34] | -19.34 | -10.02 | 14 | 27.17 | -15.54 | 0.01 | no |
| develop → trial | callback_vec | text | 7.58 | 7.76 | -0.84 [-15.08, +7.14] | -13.04 | +8.17 | 8 | 38.32 | -0.85 | 0.01 | no |

### ids attempt 6 (excluded)

2026-12-29T20:13:17Z to 2026-12-29T20:14:09Z, cpu3 100.00% busy, cpu7 19.95% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 9.10 | 7.27 | -20.92 [-27.27, -19.64] | -20.31 | -24.05 | 16 | 36.75 | -20.92 | 0.03 | no |
| develop → trial | callback_vec | null | 7.45 | 7.27 | -1.74 [-4.53, +1.65] | -1.74 | -1.85 | 11 | 21.70 | -1.75 | 0.02 | no |
| legacy → trial | callback_vec | text | 9.11 | 7.68 | -17.66 [-22.56, -6.88] | -14.58 | -20.47 | 13 | 49.58 | -17.66 | 0.01 | no |
| develop → trial | callback_vec | text | 7.29 | 7.68 | +12.83 [+1.40, +25.37] | +9.78 | +15.00 | 13 | 44.21 | +12.83 | 0.01 | no |

### ids attempt 7 (excluded)

2026-12-29T20:15:04Z to 2026-12-29T20:15:58Z, cpu3 100.00% busy, cpu7 21.89% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 9.20 | 7.33 | -20.34 [-26.88, -11.52] | -20.21 | -20.34 | 15 | 40.74 | -20.34 | 0.01 | no |
| develop → trial | callback_vec | null | 7.32 | 7.33 | +0.37 [-4.19, +9.08] | -2.77 | +1.45 | 9 | 45.08 | +0.37 | 0.01 | no |
| legacy → trial | callback_vec | text | 9.12 | 7.40 | -19.77 [-22.67, -15.03] | -19.12 | -20.42 | 15 | 23.32 | -19.77 | 0.01 | no |
| develop → trial | callback_vec | text | 7.33 | 7.40 | -0.41 [-4.92, +2.92] | -0.32 | -0.50 | 9 | 30.17 | -0.42 | 0.01 | no |

### ids attempt 8 (excluded)

2026-12-29T20:32:33Z to 2026-12-29T20:33:28Z, cpu3 100.00% busy, cpu7 30.24% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 10.39 | 7.95 | -22.51 [-24.24, -14.51] | -20.56 | -23.22 | 14 | 29.62 | -20.79 | 0.22 | no |
| develop → trial | callback_vec | null | 7.79 | 7.95 | -0.22 [-5.75, +8.31] | +1.46 | -0.42 | 9 | 40.07 | -0.15 | 0.26 | no |
| legacy → trial | callback_vec | text | 9.24 | 7.73 | -19.91 [-23.94, -13.48] | -19.92 | -18.21 | 16 | 33.92 | -18.87 | 0.11 | no |
| develop → trial | callback_vec | text | 7.66 | 7.73 | -1.08 [-5.87, +7.16] | +4.46 | -4.06 | 9 | 34.82 | -1.09 | 0.03 | no |

### ids attempt 9 (quiet)

2026-12-29T20:35:23Z to 2026-12-29T20:36:14Z, cpu3 100.00% busy, cpu7 2.48% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 8.90 | 7.16 | -19.47 [-20.77, -17.64] | -19.84 | -18.95 | 15 | 14.23 | -19.47 | 0.01 | yes |
| develop → trial | callback_vec | null | 7.15 | 7.16 | -0.46 [-4.70, +1.41] | -0.85 | +0.30 | 11 | 26.29 | -0.46 | 0.01 | no |
| legacy → trial | callback_vec | text | 8.90 | 7.13 | -20.37 [-21.48, -19.09] | -20.41 | -20.37 | 16 | 11.80 | -20.36 | 0.02 | yes |
| develop → trial | callback_vec | text | 7.16 | 7.13 | -2.14 [-10.96, +0.64] | -11.12 | +0.40 | 9 | 26.54 | -2.15 | 0.03 | no |

### weighted attempt 1 (excluded)

2026-12-29T20:40:45Z to 2026-12-29T20:41:42Z, cpu3 100.00% busy, cpu7 12.59% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 19.35 | 22.13 | +12.21 [+8.55, +14.16] | +11.47 | +13.50 | 13 | 16.20 | +12.21 | 0.02 | no |
| develop → trial | callback_vec | null | 22.39 | 22.13 | -1.32 [-4.82, +2.32] | -1.46 | +0.50 | 10 | 17.55 | -1.46 | 0.02 | no |
| legacy → trial | callback_vec | text | 30.25 | 27.11 | -11.41 [-12.85, -9.48] | -11.17 | -12.08 | 16 | 8.50 | -11.41 | 0.01 | yes |
| develop → trial | callback_vec | text | 27.12 | 27.11 | -0.86 [-6.41, +1.42] | +1.33 | -4.96 | 9 | 17.59 | -0.87 | 0.01 | no |

### weighted attempt 2 (quiet)

2026-12-29T20:41:47Z to 2026-12-29T20:42:43Z, cpu3 100.00% busy, cpu7 6.68% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 19.43 | 21.95 | +13.97 [+11.37, +15.30] | +14.35 | +13.55 | 16 | 14.38 | +13.98 | 0.01 | no |
| develop → trial | callback_vec | null | 22.05 | 21.95 | -0.59 [-4.97, +1.08] | -0.72 | -0.59 | 10 | 22.02 | -0.60 | 0.01 | no |
| legacy → trial | callback_vec | text | 30.66 | 27.22 | -11.45 [-12.31, -10.23] | -11.71 | -11.07 | 16 | 11.27 | -11.45 | 0.03 | yes |
| develop → trial | callback_vec | text | 27.27 | 27.22 | -0.27 [-1.75, +0.62] | -0.08 | -0.59 | 8 | 9.17 | -0.26 | 0.01 | no |

### weighted attempt 3 (quiet)

2026-12-29T20:44:00Z to 2026-12-29T20:44:57Z, cpu3 100.00% busy, cpu7 4.37% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 19.23 | 21.71 | +13.46 [+12.13, +14.31] | +13.46 | +13.14 | 16 | 7.89 | +13.20 | 0.02 | yes |
| develop → trial | callback_vec | null | 21.86 | 21.71 | -0.47 [-1.51, +0.40] | -0.47 | -0.94 | 10 | 4.53 | -0.58 | 0.02 | no |
| legacy → trial | callback_vec | text | 30.53 | 27.11 | -9.92 [-10.77, -7.83] | -7.98 | -10.22 | 14 | 8.87 | -10.12 | 0.02 | yes |
| develop → trial | callback_vec | text | 26.70 | 27.11 | +1.70 [+0.28, +2.92] | +2.64 | +1.19 | 12 | 14.10 | +1.70 | 0.03 | no |

## 119 source bytes

| Build | C take | Rust take | C batch | Rust batch | Loaded SHA-256 |
|---|---|---|---|---|---|
| legacy | 0x143a0 | 0x14f50 | 0x13940 | 0x15070 | dc504d8983008abdacee87e8cd50f92c5ec6fafb799f74deade03977ae23f23b |
| develop | 0x74650 | 0x8abb0 | 0x73b60 | 0x8acd0 | 779b70b3923d0fff3eb502d057d4101fef371518d03a6be24a01787b56f4be2c |
| trial | 0x74630 | 0x8ab00 | 0x73b40 | 0x8ac20 | 443e9ec24f79ed356e7c194df4a772081f98a36f36597aa19f778849e31b59cb |

### take attempt 1 (quiet)

2026-12-29T19:49:44Z to 2026-12-29T19:50:35Z, cpu3 100.00% busy, cpu7 5.03% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 13.75 | 13.35 | -2.96 [-4.08, -1.18] | -2.38 | -3.18 | 15 | 12.22 | -2.99 | 0.03 | no |
| develop → trial | put_by_take | null | 13.36 | 13.35 | -0.36 [-1.38, -0.01] | -0.86 | -0.30 | 12 | 8.17 | -0.36 | 0.03 | no |
| legacy → trial | put_by_take | text | 42.52 | 30.99 | -27.14 [-27.61, -26.28] | -27.34 | -26.89 | 16 | 8.43 | -27.15 | 0.02 | yes |
| develop → trial | put_by_take | text | 31.74 | 30.99 | -2.04 [-3.03, -1.46] | -2.36 | -1.78 | 14 | 26.13 | -2.04 | 0.01 | no |

### take attempt 2 (quiet)

2026-12-29T19:51:41Z to 2026-12-29T19:52:32Z, cpu3 100.00% busy, cpu7 4.55% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_take | null | 13.54 | 13.33 | -1.86 [-2.67, -1.47] | -1.83 | -1.86 | 14 | 5.18 | -1.87 | 0.01 | no |
| develop → trial | put_by_take | null | 13.35 | 13.33 | -0.44 [-1.32, +0.03] | -0.38 | -0.75 | 11 | 5.13 | -0.32 | 0.01 | no |
| legacy → trial | put_by_take | text | 42.68 | 30.88 | -27.49 [-27.81, -25.83] | -27.88 | -26.47 | 16 | 18.57 | -27.49 | 0.02 | yes |
| develop → trial | put_by_take | text | 31.78 | 30.88 | -2.63 [-9.64, -1.90] | -5.84 | -2.19 | 13 | 26.96 | -2.56 | 0.03 | no |

### ids attempt 1 (quiet)

2026-12-29T19:54:03Z to 2026-12-29T19:54:54Z, cpu3 100.00% busy, cpu7 5.38% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 7.53 | 7.25 | -4.91 [-10.45, -0.49] | -2.53 | -5.89 | 12 | 63.34 | -4.91 | 0.01 | no |
| develop → trial | callback_vec | null | 7.27 | 7.25 | +0.25 [-2.18, +5.33] | -0.21 | +0.25 | 8 | 58.31 | +0.25 | 0.01 | no |
| legacy → trial | callback_vec | text | 7.56 | 7.25 | -6.12 [-17.32, +1.17] | -9.95 | -4.21 | 11 | 43.99 | -6.12 | 0.01 | no |
| develop → trial | callback_vec | text | 7.22 | 7.25 | -0.67 [-11.72, +2.56] | +0.44 | -2.42 | 9 | 48.92 | -0.66 | 0.01 | no |

### ids interrupted before completion (excluded)

Only counts and launch progress survived. No timing rows. Attempt 2 starts anew.

### ids attempt 2 (quiet)

2026-12-29T20:39:25Z to 2026-12-29T20:40:15Z, cpu3 100.00% busy, cpu7 6.93% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 7.81 | 7.30 | -6.09 [-7.85, -2.75] | -7.54 | -5.70 | 13 | 18.53 | -6.09 | 0.01 | no |
| develop → trial | callback_vec | null | 7.41 | 7.30 | -1.57 [-3.74, +1.36] | -1.62 | -0.83 | 10 | 25.75 | -1.57 | 0.01 | no |
| legacy → trial | callback_vec | text | 7.73 | 7.38 | -4.13 [-5.59, -1.39] | -4.70 | -3.74 | 12 | 14.31 | -4.12 | 0.01 | no |
| develop → trial | callback_vec | text | 7.34 | 7.38 | +0.74 [-1.46, +2.39] | +1.00 | +0.41 | 9 | 18.06 | +0.74 | 0.01 | no |

### weighted attempt 1 (quiet)

2026-12-29T20:42:53Z to 2026-12-29T20:43:50Z, cpu3 100.00% busy, cpu7 7.41% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 18.81 | 21.68 | +15.66 [+11.44, +16.26] | +16.08 | +14.68 | 16 | 17.60 | +15.67 | 0.02 | no |
| develop → trial | callback_vec | null | 21.65 | 21.68 | -0.09 [-6.04, +1.21] | +0.54 | -4.22 | 8 | 18.87 | -0.09 | 0.02 | no |
| legacy → trial | callback_vec | text | 34.52 | 26.99 | -22.05 [-23.09, -20.12] | -22.52 | -21.56 | 16 | 10.72 | -22.05 | 0.02 | yes |
| develop → trial | callback_vec | text | 26.79 | 26.99 | +0.27 [-1.90, +1.79] | -0.18 | +0.28 | 8 | 11.94 | +0.27 | 0.01 | no |

### weighted attempt 2 (excluded)

2026-12-29T20:45:02Z to 2026-12-29T20:45:59Z, cpu3 100.00% busy, cpu7 10.83% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 18.84 | 21.71 | +14.81 [+14.08, +16.65] | +14.38 | +15.93 | 14 | 24.55 | +14.80 | 0.01 | no |
| develop → trial | callback_vec | null | 21.79 | 21.71 | -0.42 [-1.91, +0.72] | -0.43 | -0.42 | 9 | 19.09 | -0.42 | 0.01 | no |
| legacy → trial | callback_vec | text | 34.49 | 27.09 | -23.06 [-27.91, -21.01] | -23.19 | -23.06 | 16 | 19.96 | -23.06 | 0.01 | yes |
| develop → trial | callback_vec | text | 27.08 | 27.09 | -0.68 [-2.21, +0.85] | -1.23 | -0.04 | 11 | 12.66 | -0.68 | 0.01 | no |

### weighted attempt 3 (quiet)

2026-12-29T20:46:04Z to 2026-12-29T20:47:01Z, cpu3 100.00% busy, cpu7 4.88% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | callback_vec | null | 18.70 | 21.65 | +15.86 [+13.23, +20.72] | +15.86 | +15.69 | 15 | 18.51 | +15.86 | 0.03 | no |
| develop → trial | callback_vec | null | 21.75 | 21.65 | +0.07 [-1.34, +2.08] | -0.99 | +0.58 | 9 | 19.06 | +0.06 | 0.03 | no |
| legacy → trial | callback_vec | text | 33.97 | 26.46 | -21.47 [-22.63, -19.56] | -21.47 | -20.64 | 16 | 7.26 | -21.47 | 0.01 | yes |
| develop → trial | callback_vec | text | 26.68 | 26.46 | -0.33 [-1.62, +0.69] | -1.32 | +0.47 | 10 | 7.56 | -0.31 | 0.01 | no |

## Both quiet series

| Bytes | Caller | Label | Baseline | First | Second | Trial |
|---:|---|---|---|---|---|---|
| 106 | take | null | legacy | inconclusive | inconclusive | inconclusive |
| 106 | take | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | take | text | legacy | gain | gain | gain |
| 106 | take | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | ids | null | legacy | gain | gain | gain |
| 106 | ids | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | ids | text | legacy | gain | gain | gain |
| 106 | ids | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | weighted | null | legacy | inconclusive | loss | inconclusive |
| 106 | weighted | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | weighted | text | legacy | gain | gain | gain |
| 106 | weighted | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | take | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | take | null | develop | inconclusive | inconclusive | inconclusive |
| 119 | take | text | legacy | gain | gain | gain |
| 119 | take | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | ids | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | ids | null | develop | inconclusive | inconclusive | inconclusive |
| 119 | ids | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | ids | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | weighted | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | weighted | null | develop | inconclusive | inconclusive | inconclusive |
| 119 | weighted | text | legacy | gain | gain | gain |
| 119 | weighted | text | develop | inconclusive | inconclusive | inconclusive |

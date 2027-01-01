# Paired 16-row calls on the query merge

Positive means slower on develop. Parentheses give offsets modulo 64.

## 106 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 (16) | 0x1690 (16) | 0x1d30 (48) | 0x13930 (48) | 0x15060 (32) |
| develop | 0x154d | 0x2231 | 0x74740 | 0x8b0d0 (16) | 0x1680 (0) | 0x1d40 (0) | 0x73ae0 (32) | 0x8b620 (32) |

Loaded legacy SHA-256 `169b63753b5a846a3edfcac5cf88a070a0c18466491dda3899d285c3085cb462`

Loaded develop SHA-256 `3a92e04d8505b444db23ad020e720a4fc23361ab0aa783332a29c23eaafd2f48`

### 106 heap series 1 (busy sibling, excluded)

2026-12-31T14:41:23Z to 2026-12-31T14:42:01Z, cpu3 100.00% busy, cpu7 23.28% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.72 | 50.73 | +0.55 [-2.92, +2.02] | +0.55 | -0.84 | 9 | 26.87 | +0.55 | 0.01 | no |
| legacy → develop | put_slice | text | 739.94 | 746.24 | -0.00 [-5.21, +12.23] | -1.73 | +2.26 | 8 | 58.48 | -0.00 | 0.01 | no |

### 106 heap series 2 (busy sibling, excluded)

2026-12-31T14:42:16Z to 2026-12-31T14:42:53Z, cpu3 100.00% busy, cpu7 17.58% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.19 | 50.10 | +0.85 [-0.23, +4.97] | +0.04 | +7.30 | 11 | 32.96 | +0.85 | 0.01 | no |
| legacy → develop | put_slice | text | 737.88 | 747.64 | -0.20 [-2.51, +1.63] | -0.20 | -0.53 | 10 | 38.03 | -0.21 | 0.02 | no |

### 106 heap series 3 (busy sibling, excluded)

2026-12-31T14:49:03Z to 2026-12-31T14:49:40Z, cpu3 100.00% busy, cpu7 19.77% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.62 | 49.83 | +0.82 [-1.77, +9.38] | -0.82 | +1.50 | 9 | 40.67 | +0.83 | 0.01 | no |
| legacy → develop | put_slice | text | 777.46 | 752.10 | -6.57 [-21.27, +7.66] | -6.57 | -11.11 | 11 | 44.34 | -6.57 | 0.01 | no |

### 106 heap series 4 (busy sibling, excluded)

2026-12-31T14:50:00Z to 2026-12-31T14:50:39Z, cpu3 100.00% busy, cpu7 15.72% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.75 | 49.96 | +0.60 [-0.37, +2.43] | +0.64 | +0.51 | 11 | 43.31 | +0.60 | 0.01 | no |
| legacy → develop | put_slice | text | 738.54 | 736.18 | -1.97 [-14.05, -0.01] | -6.89 | -0.35 | 12 | 45.40 | -1.95 | 0.02 | no |

### 106 heap series 5 (quiet)

2026-12-31T14:50:44Z to 2026-12-31T14:51:20Z, cpu3 100.00% busy, cpu7 2.36% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.91 | 49.33 | +0.76 [+0.25, +3.42] | +0.48 | +2.21 | 13 | 11.35 | +0.76 | 0.01 | no |
| legacy → develop | put_slice | text | 728.94 | 726.02 | +0.11 [-3.68, +3.39] | -2.25 | +2.51 | 9 | 7.40 | +0.10 | 0.01 | no |

### 106 heap series 6 (quiet)

2026-12-31T14:57:39Z to 2026-12-31T14:58:17Z, cpu3 100.00% busy, cpu7 5.18% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.96 | 49.67 | +1.48 [+0.45, +3.64] | +1.79 | +1.44 | 14 | 15.07 | +1.80 | 0.02 | no |
| legacy → develop | put_slice | text | 730.46 | 727.51 | -0.33 [-1.24, +0.54] | -0.67 | -0.02 | 10 | 18.41 | -0.33 | 0.03 | no |

### 106 control series 1 (busy sibling, excluded)

2026-12-31T14:51:25Z to 2026-12-31T14:52:02Z, cpu3 100.00% busy, cpu7 12.08% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.11 | 49.69 | +1.16 [+0.16, +1.82] | +1.19 | +1.15 | 14 | 22.62 | +1.16 | 0.01 | no |
| legacy → develop | put_slice | text | 730.01 | 725.60 | -0.52 [-4.26, -0.11] | -0.78 | -0.43 | 12 | 15.65 | -0.52 | 0.03 | no |

### 106 control series 2 (quiet)

2026-12-31T14:52:28Z to 2026-12-31T14:53:06Z, cpu3 100.00% busy, cpu7 3.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.72 | 49.07 | +0.83 [+0.22, +1.81] | +1.63 | +0.75 | 13 | 15.81 | +0.84 | 0.02 | no |
| legacy → develop | put_slice | text | 727.19 | 722.47 | -1.47 [-4.06, +0.55] | -1.47 | -1.15 | 9 | 8.59 | -1.08 | 0.02 | no |

### 106 control series 3 (quiet)

2026-12-31T14:58:22Z to 2026-12-31T14:58:59Z, cpu3 100.00% busy, cpu7 3.59% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.53 | 48.84 | +0.39 [-0.80, +1.43] | +0.25 | +0.63 | 10 | 3.97 | +0.38 | 0.02 | no |
| legacy → develop | put_slice | text | 723.50 | 725.57 | +0.80 [+0.05, +2.78] | +1.06 | +0.75 | 12 | 7.88 | +0.73 | 0.02 | no |

### 106 ids series 1 (quiet)

2026-12-31T14:53:16Z to 2026-12-31T14:53:50Z, cpu3 100.00% busy, cpu7 1.10% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 8.74 | 7.13 | -18.22 [-19.48, -17.90] | -18.07 | -18.45 | 16 | 6.35 | -18.13 | 0.03 | yes |
| legacy → develop | callback_vec | text | 8.70 | 7.15 | -17.47 [-18.52, -14.37] | -17.37 | -17.47 | 16 | 9.79 | -17.46 | 0.02 | yes |

### 106 ids series 2 (quiet)

2026-12-31T14:59:09Z to 2026-12-31T14:59:44Z, cpu3 100.00% busy, cpu7 2.35% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 8.70 | 7.19 | -17.69 [-18.00, -16.65] | -17.77 | -17.58 | 15 | 6.23 | -17.66 | 0.02 | yes |
| legacy → develop | callback_vec | text | 8.74 | 7.18 | -17.67 [-18.63, -16.53] | -17.89 | -17.30 | 15 | 9.01 | -17.66 | 0.02 | yes |

### 106 weighted series 1 (quiet)

2026-12-31T14:53:55Z to 2026-12-31T14:54:32Z, cpu3 100.00% busy, cpu7 1.24% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 18.90 | 21.55 | +14.05 [+13.67, +14.29] | +13.94 | +14.23 | 16 | 0.95 | +14.04 | 0.02 | yes |
| legacy → develop | callback_vec | text | 29.56 | 26.22 | -11.37 [-11.67, -11.12] | -11.34 | -11.40 | 16 | 10.06 | -11.40 | 0.03 | yes |

### 106 weighted series 2 (quiet)

2026-12-31T14:59:49Z to 2026-12-31T15:00:26Z, cpu3 100.00% busy, cpu7 1.26% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 18.93 | 21.66 | +14.43 [+13.19, +14.84] | +14.48 | +13.42 | 16 | 2.21 | +14.43 | 0.01 | yes |
| legacy → develop | callback_vec | text | 29.70 | 26.26 | -11.44 [-11.84, -10.93] | -11.22 | -11.77 | 15 | 2.15 | -11.44 | 0.01 | yes |

## 119 source bytes

| Build | Heap call | Control call | Write entry | Rust writer | ID | Weighted | Batch entry | Rust dispatch |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 (32) | 0x1690 (16) | 0x1d30 (48) | 0x13940 (0) | 0x15070 (48) |
| develop | 0x154d | 0x2231 | 0x74790 | 0x8b120 (32) | 0x1680 (0) | 0x1d40 (0) | 0x73b30 (48) | 0x8b670 (48) |

Loaded legacy SHA-256 `beedcccc98aa3f2c7ce7116840def4841e2b4179c78de203a354e6df73ef9cb5`

Loaded develop SHA-256 `f80ea48b90a78d12ddf13f59d109125c73e0e158984b52246e5da8f70d5bd500`

### 119 heap series 1 (quiet)

2026-12-31T14:54:47Z to 2026-12-31T14:55:26Z, cpu3 100.00% busy, cpu7 2.16% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.26 | 50.21 | -2.18 [-2.62, -1.83] | -2.06 | -2.19 | 16 | 12.98 | -2.18 | 0.05 | no |
| legacy → develop | put_slice | text | 743.33 | 737.98 | -0.78 [-1.91, +0.09] | -0.97 | -0.72 | 11 | 3.69 | -0.79 | 0.02 | no |

### 119 heap series 2 (quiet)

2026-12-31T15:00:31Z to 2026-12-31T15:01:09Z, cpu3 100.00% busy, cpu7 2.93% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.31 | 50.08 | -2.55 [-2.82, -1.84] | -2.46 | -2.55 | 15 | 4.21 | -2.55 | 0.03 | no |
| legacy → develop | put_slice | text | 742.35 | 735.69 | -0.30 [-1.82, +1.27] | +0.09 | -0.31 | 9 | 10.84 | -0.30 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-31T14:55:31Z to 2026-12-31T14:56:09Z, cpu3 100.00% busy, cpu7 4.03% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.34 | 49.79 | -3.43 [-6.33, -2.88] | -3.23 | -3.80 | 16 | 11.02 | -3.44 | 0.01 | no |
| legacy → develop | put_slice | text | 739.22 | 732.78 | -0.58 [-1.35, +0.54] | -1.43 | +0.43 | 10 | 13.59 | -0.57 | 0.01 | no |

### 119 control series 2 (quiet)

2026-12-31T15:01:14Z to 2026-12-31T15:01:51Z, cpu3 100.00% busy, cpu7 4.86% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.87 | 50.06 | -3.29 [-4.20, -3.00] | -3.30 | -3.22 | 15 | 7.73 | -3.29 | 0.03 | no |
| legacy → develop | put_slice | text | 742.07 | 736.48 | -0.37 [-2.68, -0.04] | -0.37 | -0.33 | 13 | 9.09 | -0.37 | 0.01 | no |

### 119 ids series 1 (quiet)

2026-12-31T14:56:14Z to 2026-12-31T14:56:46Z, cpu3 100.00% busy, cpu7 2.46% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 7.57 | 7.23 | -4.08 [-5.79, -1.34] | -4.08 | -4.48 | 13 | 17.95 | -4.65 | 0.03 | no |
| legacy → develop | callback_vec | text | 7.59 | 7.25 | -4.45 [-6.32, -3.73] | -3.95 | -5.57 | 15 | 19.03 | -4.45 | 0.01 | no |

### 119 ids series 2 (quiet)

2026-12-31T15:02:01Z to 2026-12-31T15:02:33Z, cpu3 100.00% busy, cpu7 1.96% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 7.57 | 7.26 | -4.38 [-4.90, -2.71] | -4.70 | -3.25 | 15 | 6.23 | -4.64 | 0.02 | no |
| legacy → develop | callback_vec | text | 7.60 | 7.26 | -4.46 [-6.40, -3.41] | -4.47 | -4.25 | 16 | 14.24 | -4.45 | 0.02 | no |

### 119 weighted series 1 (quiet)

2026-12-31T14:56:51Z to 2026-12-31T14:57:29Z, cpu3 100.00% busy, cpu7 1.24% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 18.45 | 21.51 | +16.64 [+16.02, +17.43] | +16.26 | +17.02 | 15 | 2.84 | +16.63 | 0.03 | yes |
| legacy → develop | callback_vec | text | 33.30 | 26.62 | -20.15 [-20.46, -19.86] | -20.36 | -19.86 | 16 | 5.94 | -20.15 | 0.02 | yes |

### 119 weighted series 2 (quiet)

2026-12-31T15:02:43Z to 2026-12-31T15:03:21Z, cpu3 100.00% busy, cpu7 2.72% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | callback_vec | null | 18.44 | 21.63 | +17.18 [+16.32, +18.25] | +17.75 | +16.68 | 16 | 6.84 | +17.18 | 0.02 | yes |
| legacy → develop | callback_vec | text | 33.53 | 26.80 | -20.15 [-20.95, -19.71] | -20.31 | -20.15 | 16 | 5.16 | -20.08 | 0.02 | yes |

## Both quiet series

| Source bytes | Caller | Label | First | Second | Result |
|---:|---|---|---|---|---|
| 106 | heap | null | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | inconclusive | inconclusive | inconclusive |
| 106 | control | null | inconclusive | inconclusive | inconclusive |
| 106 | control | text | inconclusive | inconclusive | inconclusive |
| 106 | ids | null | gain | gain | gain |
| 106 | ids | text | gain | gain | gain |
| 106 | weighted | null | loss | loss | loss |
| 106 | weighted | text | gain | gain | gain |
| 119 | heap | null | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | inconclusive | inconclusive | inconclusive |
| 119 | control | null | inconclusive | inconclusive | inconclusive |
| 119 | control | text | inconclusive | inconclusive | inconclusive |
| 119 | ids | null | inconclusive | inconclusive | inconclusive |
| 119 | ids | text | inconclusive | inconclusive | inconclusive |
| 119 | weighted | null | loss | loss | loss |
| 119 | weighted | text | gain | gain | gain |

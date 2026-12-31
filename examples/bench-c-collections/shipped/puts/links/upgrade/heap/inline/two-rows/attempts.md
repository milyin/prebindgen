# Paired 16-row weighted subscriber calls

Positive means slower for the second subscriber. Clears applies to one series.

## 106 source bytes

| Subscriber | Batch (mod 64) | Bytes | C entry (mod 64) | Rust dispatch (mod 64) |
|---|---:|---:|---:|---:|
| legacy-original | 0x1d30 (48) | 105 | 0x13930 (48) | 0x15060 (32) |
| legacy-trial | 0x1d30 (48) | 260 | 0x13930 (48) | 0x15060 (32) |
| develop-original | 0x1d40 (0) | 105 | 0x73ae0 (32) | 0x8b620 (32) |
| develop-trial | 0x1d40 (0) | 260 | 0x73ae0 (32) | 0x8b620 (32) |

legacy loaded SHA-256 `7d990b3e0915b840ac40782243d4b886b67070818f40070c44f9de840a41e60e`

develop loaded SHA-256 `0e6a74d6c6686ef6caffba85901461e1211463aed7ccc4cdab4640cdb60661ce`

### 106 legacy-loop series 1 (busy sibling, excluded)

2026-12-31T16:10:29Z to 2026-12-31T16:11:05Z, cpu3 100.00% busy, cpu7 12.85% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 19.15 | 16.21 | -15.19 [-16.53, -13.50] | -14.35 | -15.33 | 15 | 13.51 | -15.09 | 0.03 | yes |
| legacy-original → legacy-trial | callback_vec | text | 30.03 | 29.12 | -2.58 [-6.94, -1.29] | -4.34 | -1.83 | 14 | 25.12 | -2.59 | 0.01 | no |

### 106 legacy-loop series 2 (quiet)

2026-12-31T16:11:15Z to 2026-12-31T16:11:49Z, cpu3 100.00% busy, cpu7 3.02% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 18.91 | 15.92 | -15.95 [-16.70, -15.30] | -15.83 | -16.21 | 16 | 10.58 | -15.95 | 0.02 | yes |
| legacy-original → legacy-trial | callback_vec | text | 29.52 | 28.94 | -2.09 [-2.73, +0.57] | -0.95 | -2.53 | 11 | 8.59 | -2.09 | 0.02 | no |

### 106 legacy-loop series 3 (busy sibling, excluded)

2026-12-31T16:34:15Z to 2026-12-31T16:34:52Z, cpu3 100.00% busy, cpu7 15.60% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 19.29 | 16.34 | -15.66 [-17.41, -12.69] | -16.63 | -15.01 | 16 | 17.34 | -15.67 | 0.06 | no |
| legacy-original → legacy-trial | callback_vec | text | 30.47 | 29.65 | -2.50 [-7.92, -0.74] | -1.89 | -5.03 | 13 | 44.84 | -2.50 | 0.04 | no |

### 106 legacy-loop series 4 (quiet)

2026-12-31T16:40:07Z to 2026-12-31T16:40:42Z, cpu3 100.00% busy, cpu7 7.33% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 19.23 | 16.17 | -15.80 [-16.44, -15.09] | -15.80 | -15.75 | 16 | 9.09 | -15.80 | 0.02 | yes |
| legacy-original → legacy-trial | callback_vec | text | 30.11 | 29.15 | -3.07 [-8.10, -2.34] | -4.24 | -2.51 | 14 | 15.07 | -3.08 | 0.01 | no |

### 106 develop-loop series 1 (busy sibling, excluded)

2026-12-31T16:12:19Z to 2026-12-31T16:12:53Z, cpu3 100.00% busy, cpu7 18.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 22.50 | 13.36 | -39.61 [-42.78, -26.57] | -40.44 | -35.87 | 16 | 60.40 | -40.20 | 0.03 | no |
| develop-original → develop-trial | callback_vec | text | 26.62 | 25.04 | -4.71 [-7.05, +1.45] | -1.16 | -5.42 | 11 | 21.15 | -4.70 | 0.03 | no |

### 106 develop-loop series 2 (quiet)

2026-12-31T16:16:03Z to 2026-12-31T16:16:36Z, cpu3 100.00% busy, cpu7 4.25% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 21.97 | 12.84 | -41.02 [-41.83, -39.47] | -40.16 | -41.06 | 16 | 17.39 | -41.02 | 0.02 | yes |
| develop-original → develop-trial | callback_vec | text | 26.37 | 24.78 | -5.63 [-7.05, -4.93] | -5.77 | -5.25 | 14 | 16.03 | -5.63 | 0.02 | no |

### 106 develop-loop series 3 (quiet)

2026-12-31T16:42:22Z to 2026-12-31T16:42:55Z, cpu3 100.00% busy, cpu7 7.51% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 21.80 | 12.99 | -40.85 [-41.28, -40.29] | -40.69 | -41.11 | 16 | 23.77 | -40.77 | 0.01 | yes |
| develop-original → develop-trial | callback_vec | text | 26.51 | 25.01 | -5.27 [-5.79, -3.14] | -5.53 | -5.05 | 13 | 27.13 | -5.28 | 0.02 | no |

### 106 trial-upgrade series 1 (quiet)

2026-12-31T16:30:23Z to 2026-12-31T16:30:54Z, cpu3 100.00% busy, cpu7 9.02% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-trial → develop-trial | callback_vec | null | 16.12 | 12.98 | -19.35 [-20.58, -17.03] | -18.87 | -19.51 | 16 | 11.51 | -19.35 | 0.01 | yes |
| legacy-trial → develop-trial | callback_vec | text | 30.14 | 25.33 | -16.76 [-17.97, -13.03] | -14.95 | -17.91 | 16 | 24.04 | -16.76 | 0.01 | no |

### 106 trial-upgrade series 2 (busy sibling, excluded)

2026-12-31T16:43:05Z to 2026-12-31T16:43:37Z, cpu3 100.00% busy, cpu7 14.00% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-trial → develop-trial | callback_vec | null | 16.92 | 13.27 | -19.67 [-24.88, -16.53] | -20.61 | -19.15 | 16 | 29.49 | -19.68 | 0.03 | no |
| legacy-trial → develop-trial | callback_vec | text | 29.45 | 25.28 | -13.56 [-19.87, -10.57] | -12.89 | -14.86 | 16 | 23.54 | -13.57 | 0.02 | no |

### 106 trial-upgrade series 3 (quiet)

2026-12-31T16:43:57Z to 2026-12-31T16:44:28Z, cpu3 100.00% busy, cpu7 3.90% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-trial → develop-trial | callback_vec | null | 16.09 | 12.84 | -19.34 [-20.24, -18.42] | -19.54 | -18.81 | 16 | 15.42 | -19.35 | 0.01 | yes |
| legacy-trial → develop-trial | callback_vec | text | 29.36 | 24.96 | -14.66 [-15.24, -14.09] | -14.62 | -14.66 | 16 | 8.09 | -14.66 | 0.01 | yes |

### 106 caller-upgrade series 1 (quiet)

2026-12-31T16:30:59Z to 2026-12-31T16:31:31Z, cpu3 100.00% busy, cpu7 2.66% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → develop-trial | callback_vec | null | 18.95 | 12.78 | -32.55 [-32.89, -31.85] | -32.77 | -31.95 | 16 | 4.85 | -32.75 | 0.02 | yes |
| legacy-original → develop-trial | callback_vec | text | 29.65 | 24.81 | -16.60 [-17.06, -15.83] | -16.79 | -16.01 | 16 | 3.91 | -16.60 | 0.01 | yes |

### 106 caller-upgrade series 2 (quiet)

2026-12-31T16:44:33Z to 2026-12-31T16:45:06Z, cpu3 100.00% busy, cpu7 7.67% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → develop-trial | callback_vec | null | 19.09 | 13.09 | -32.50 [-33.53, -27.90] | -33.39 | -29.54 | 16 | 28.07 | -32.50 | 0.02 | yes |
| legacy-original → develop-trial | callback_vec | text | 29.96 | 24.89 | -16.41 [-19.83, -15.66] | -16.41 | -16.28 | 16 | 12.56 | -16.40 | 0.01 | yes |

## 119 source bytes

| Subscriber | Batch (mod 64) | Bytes | C entry (mod 64) | Rust dispatch (mod 64) |
|---|---:|---:|---:|---:|
| legacy-original | 0x1d30 (48) | 105 | 0x13940 (0) | 0x15070 (48) |
| legacy-trial | 0x1d30 (48) | 260 | 0x13940 (0) | 0x15070 (48) |
| develop-original | 0x1d40 (0) | 105 | 0x73b30 (48) | 0x8b670 (48) |
| develop-trial | 0x1d40 (0) | 260 | 0x73b30 (48) | 0x8b670 (48) |

legacy loaded SHA-256 `993a81e4401c12f948894336668820c139f2e511bfca73956fe6769643a8b131`

develop loaded SHA-256 `3265a58a278519385184888b475ed5fe1a99758c71e01f9a9e3bb1ed074c5dc1`

### 119 legacy-loop series 1 (quiet)

2026-12-31T16:31:42Z to 2026-12-31T16:32:17Z, cpu3 100.00% busy, cpu7 3.30% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 18.51 | 14.99 | -18.85 [-20.69, -18.13] | -19.65 | -18.72 | 16 | 9.80 | -18.85 | 0.02 | yes |
| legacy-original → legacy-trial | callback_vec | text | 33.37 | 32.04 | -4.23 [-4.57, -3.27] | -4.20 | -4.24 | 15 | 13.77 | -4.22 | 0.02 | no |

### 119 legacy-loop series 2 (busy sibling, excluded)

2026-12-31T16:45:11Z to 2026-12-31T16:45:48Z, cpu3 100.00% busy, cpu7 11.82% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 18.81 | 15.20 | -19.17 [-20.72, -17.74] | -20.02 | -18.14 | 16 | 14.88 | -19.35 | 0.02 | yes |
| legacy-original → legacy-trial | callback_vec | text | 34.09 | 32.62 | -3.21 [-7.53, -1.31] | -3.21 | -2.93 | 13 | 35.41 | -3.21 | 0.03 | no |

### 119 legacy-loop series 3 (quiet)

2026-12-31T16:46:03Z to 2026-12-31T16:46:39Z, cpu3 100.00% busy, cpu7 4.28% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → legacy-trial | callback_vec | null | 18.50 | 14.97 | -19.14 [-19.43, -18.44] | -19.14 | -19.36 | 16 | 7.13 | -19.13 | 0.01 | yes |
| legacy-original → legacy-trial | callback_vec | text | 34.03 | 32.71 | -4.40 [-7.06, -2.36] | -4.50 | -4.40 | 13 | 14.71 | -4.42 | 0.01 | no |

### 119 develop-loop series 1 (quiet)

2026-12-31T16:32:22Z to 2026-12-31T16:32:55Z, cpu3 100.00% busy, cpu7 2.08% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 21.58 | 12.82 | -40.65 [-41.01, -39.62] | -41.00 | -40.32 | 16 | 10.20 | -40.65 | 0.01 | yes |
| develop-original → develop-trial | callback_vec | text | 26.87 | 24.89 | -7.15 [-7.79, -6.66] | -7.06 | -7.22 | 16 | 4.92 | -7.15 | 0.03 | yes |

### 119 develop-loop series 2 (busy sibling, excluded)

2026-12-31T16:51:14Z to 2026-12-31T16:51:50Z, cpu3 100.00% busy, cpu7 39.17% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 24.77 | 14.61 | -41.98 [-49.59, -36.38] | -41.98 | -44.00 | 16 | 51.65 | -41.98 | 0.02 | no |
| develop-original → develop-trial | callback_vec | text | 29.09 | 27.72 | -2.86 [-11.43, +3.20] | -4.74 | -1.79 | 9 | 21.93 | -2.86 | 0.02 | no |

### 119 develop-loop series 3 (quiet)

2026-12-31T16:52:00Z to 2026-12-31T16:52:32Z, cpu3 100.00% busy, cpu7 8.71% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| develop-original → develop-trial | callback_vec | null | 21.88 | 12.97 | -41.11 [-41.61, -40.28] | -41.11 | -40.95 | 16 | 23.83 | -41.11 | 0.02 | yes |
| develop-original → develop-trial | callback_vec | text | 26.78 | 24.97 | -6.90 [-7.34, -5.78] | -7.12 | -6.57 | 16 | 17.49 | -6.90 | 0.02 | no |

### 119 trial-upgrade series 1 (quiet)

2026-12-31T16:33:00Z to 2026-12-31T16:33:32Z, cpu3 100.00% busy, cpu7 4.91% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-trial → develop-trial | callback_vec | null | 15.01 | 12.93 | -14.32 [-17.35, -12.14] | -15.00 | -12.30 | 16 | 38.36 | -14.32 | 0.01 | no |
| legacy-trial → develop-trial | callback_vec | text | 32.27 | 24.84 | -22.64 [-23.49, -21.04] | -22.82 | -21.17 | 16 | 9.58 | -22.64 | 0.01 | yes |

### 119 trial-upgrade series 2 (quiet)

2026-12-31T16:52:53Z to 2026-12-31T16:53:23Z, cpu3 100.00% busy, cpu7 3.40% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-trial → develop-trial | callback_vec | null | 15.04 | 12.84 | -14.90 [-15.40, -13.73] | -15.04 | -14.78 | 16 | 3.89 | -14.90 | 0.02 | yes |
| legacy-trial → develop-trial | callback_vec | text | 32.49 | 24.98 | -22.80 [-23.58, -22.60] | -22.98 | -22.68 | 16 | 6.97 | -22.80 | 0.01 | yes |

### 119 caller-upgrade series 1 (quiet)

2026-12-31T16:33:37Z to 2026-12-31T16:34:10Z, cpu3 100.00% busy, cpu7 9.64% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → develop-trial | callback_vec | null | 18.49 | 13.15 | -29.54 [-30.59, -27.52] | -30.07 | -29.03 | 16 | 27.74 | -29.54 | 0.03 | yes |
| legacy-original → develop-trial | callback_vec | text | 33.84 | 25.29 | -25.29 [-28.49, -23.93] | -25.40 | -25.29 | 16 | 17.60 | -25.30 | 0.01 | yes |

### 119 caller-upgrade series 2 (quiet)

2026-12-31T16:53:28Z to 2026-12-31T16:54:01Z, cpu3 100.00% busy, cpu7 2.04% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy-original → develop-trial | callback_vec | null | 18.43 | 12.77 | -30.82 [-31.02, -30.39] | -30.37 | -31.03 | 16 | 6.15 | -30.82 | 0.01 | yes |
| legacy-original → develop-trial | callback_vec | text | 33.47 | 24.90 | -25.89 [-26.54, -25.13] | -26.04 | -25.76 | 16 | 14.62 | -25.89 | 0.02 | yes |

## Both quiet series

| Source bytes | Pair | Label | First | Second | Result |
|---:|---|---|---|---|---|
| 106 | legacy-loop | null | gain | gain | gain |
| 106 | legacy-loop | text | inconclusive | inconclusive | inconclusive |
| 106 | develop-loop | null | gain | gain | gain |
| 106 | develop-loop | text | inconclusive | inconclusive | inconclusive |
| 106 | trial-upgrade | null | gain | gain | gain |
| 106 | trial-upgrade | text | inconclusive | gain | inconclusive |
| 106 | caller-upgrade | null | gain | gain | gain |
| 106 | caller-upgrade | text | gain | gain | gain |
| 119 | legacy-loop | null | gain | gain | gain |
| 119 | legacy-loop | text | inconclusive | inconclusive | inconclusive |
| 119 | develop-loop | null | gain | gain | gain |
| 119 | develop-loop | text | gain | inconclusive | inconclusive |
| 119 | trial-upgrade | null | inconclusive | gain | inconclusive |
| 119 | trial-upgrade | text | gain | gain | gain |
| 119 | caller-upgrade | null | gain | gain | gain |
| 119 | caller-upgrade | text | gain | gain | gain |

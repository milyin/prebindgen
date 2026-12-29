# Label-first Clone on the second 16-row write

## 106 source bytes

| Build | Entry (B) | Writer (B) | Row clone symbol (B) | Sum (B) | Library .text (B) |
|---|---|---|---|---:|---:|
| develop | 0x74770 (315) | 0x8a730 (604) | absent | 919 | 582288 |
| trial | 0x74740 (315) | 0x8d3f0 (556) | 0x8ded0 (187) | 1058 | 582048 |

| Build | Labels | Work | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |
|---|---|---|---:|---:|---:|---:|---:|---:|
| develop | null | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| develop | null | clone × 1 | 26 | 6 | 3 | 3 | 0 | 0 |
| develop | null | drop × 1 | 6 | 0 | 1 | 2 | 0 | 0 |
| develop | null | writer | 575 | 123 | 68 | 84 | 3 | 1 |
| develop | null | with C entry | 589 | 129 | 68 | 84 | 4 | 2 |
| develop | text | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| develop | text | clone × 1 | 43 | 11 | 4 | 4 | 3 | 0 |
| develop | text | drop × 1 | 17 | 0 | 2 | 3 | 2 | 0 |
| develop | text | writer | 1023 | 203 | 100 | 116 | 83 | 1 |
| develop | text | with C entry | 1037 | 209 | 100 | 116 | 84 | 2 |
| trial | null | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| trial | null | clone × 1 | 21 | 1 | 3 | 3 | 0 | 0 |
| trial | null | drop × 1 | 6 | 0 | 1 | 2 | 0 | 0 |
| trial | null | writer | 495 | 43 | 68 | 84 | 3 | 1 |
| trial | null | with C entry | 509 | 49 | 68 | 84 | 4 | 2 |
| trial | text | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| trial | text | clone × 1 | 35 | 3 | 4 | 4 | 3 | 0 |
| trial | text | drop × 1 | 17 | 0 | 2 | 3 | 2 | 0 |
| trial | text | writer | 895 | 75 | 100 | 116 | 83 | 1 |
| trial | text | with C entry | 909 | 81 | 100 | 116 | 84 | 2 |

| Build | Heap call | Control call | Entry | Writer | Loaded SHA-256 |
|---|---|---|---|---|---|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 | e5b34afb462982efc28e47f24889c2225b04fa3eeb3257accb3f9107240f0292 |
| develop | 0x154d | 0x2231 | 0x74770 | 0x8a730 | 07043d9b265b61a2f5fa4157bb1e32b77f3f6401ab69d43e7352c2eef10559d0 |
| trial | 0x154d | 0x2231 | 0x74740 | 0x8d3f0 | 5032367b5e460164248df4b567696348ad690c7714085ebed36297e5f449c36e |

Positive means slower on the right. Clears applies to one series.

### 106 heap series 1 (quiet)

2026-12-29T14:19:32Z to 2026-12-29T14:20:31Z, cpu3 99.97% busy, cpu7 8.68% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.04 | 52.91 | +5.77 [+4.79, +7.65] | +5.73 | +6.56 | 15 | 11.57 | +5.71 | 0.02 | no |
| legacy → trial | put_slice | null | 50.04 | 35.86 | -28.22 [-29.26, -27.98] | -28.63 | -28.07 | 16 | 11.12 | -28.22 | 0.03 | yes |
| develop → trial | put_slice | null | 52.91 | 35.86 | -32.13 [-32.98, -31.84] | -32.20 | -32.08 | 16 | 6.95 | -32.07 | 0.02 | yes |
| legacy → develop | put_slice | text | 746.88 | 750.85 | +1.13 [-2.64, +2.56] | +0.17 | +1.47 | 10 | 14.36 | +1.47 | 0.01 | no |
| legacy → trial | put_slice | text | 746.88 | 728.94 | -1.89 [-5.97, -0.09] | -1.34 | -2.94 | 12 | 18.69 | -1.31 | 0.01 | no |
| develop → trial | put_slice | text | 750.85 | 728.94 | -2.63 [-3.96, -1.85] | -2.98 | -2.33 | 13 | 14.36 | -2.64 | 0.01 | no |

### 106 heap series 2 (quiet)

2026-12-29T14:31:28Z to 2026-12-29T14:32:28Z, cpu3 100.00% busy, cpu7 5.09% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.85 | 51.89 | +6.38 [+4.18, +8.53] | +7.56 | +5.26 | 14 | 17.59 | +6.38 | 0.01 | no |
| legacy → trial | put_slice | null | 48.85 | 35.38 | -26.25 [-28.74, -20.47] | -28.38 | -23.22 | 16 | 26.09 | -26.25 | 0.01 | yes |
| develop → trial | put_slice | null | 51.89 | 35.38 | -31.17 [-32.67, -28.15] | -32.29 | -27.10 | 16 | 29.43 | -31.15 | 0.01 | yes |
| legacy → develop | put_slice | text | 721.97 | 735.09 | +1.56 [-0.09, +3.39] | +0.99 | +1.74 | 11 | 15.81 | +1.20 | 0.02 | no |
| legacy → trial | put_slice | text | 721.97 | 711.29 | -2.07 [-2.76, -0.59] | -2.14 | -1.78 | 12 | 9.87 | -2.06 | 0.02 | no |
| develop → trial | put_slice | text | 735.09 | 711.29 | -2.89 [-4.65, -0.85] | -2.85 | -2.90 | 12 | 9.87 | -2.73 | 0.02 | no |

### 106 control series 1 (quiet)

2026-12-29T14:21:01Z to 2026-12-29T14:21:59Z, cpu3 100.00% busy, cpu7 5.47% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.76 | 52.32 | +7.21 [+4.56, +11.73] | +10.21 | +6.64 | 14 | 23.83 | +8.17 | 0.05 | no |
| legacy → trial | put_slice | null | 48.76 | 35.10 | -27.84 [-28.98, -27.10] | -27.99 | -27.84 | 16 | 17.69 | -27.65 | 0.03 | yes |
| develop → trial | put_slice | null | 52.32 | 35.10 | -33.53 [-35.88, -31.57] | -35.05 | -32.58 | 16 | 12.49 | -33.54 | 0.04 | yes |
| legacy → develop | put_slice | text | 725.24 | 729.89 | +0.41 [-1.51, +1.97] | -0.73 | +1.01 | 9 | 8.74 | +0.41 | 0.01 | no |
| legacy → trial | put_slice | text | 725.24 | 708.63 | -3.05 [-4.21, +0.44] | -3.37 | -2.74 | 12 | 22.60 | -3.21 | 0.05 | no |
| develop → trial | put_slice | text | 729.89 | 708.63 | -3.61 [-4.14, +7.22] | -3.41 | -3.61 | 11 | 16.43 | -3.63 | 0.03 | no |

### 106 control series 2 (quiet)

2026-12-29T14:32:33Z to 2026-12-29T14:33:31Z, cpu3 100.00% busy, cpu7 3.45% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.50 | 52.07 | +8.05 [+6.42, +12.45] | +8.05 | +8.24 | 14 | 16.07 | +8.05 | 0.03 | no |
| legacy → trial | put_slice | null | 48.50 | 35.47 | -27.14 [-28.08, -26.50] | -26.68 | -27.80 | 16 | 8.32 | -26.94 | 0.02 | yes |
| develop → trial | put_slice | null | 52.07 | 35.47 | -31.97 [-33.84, -31.71] | -31.93 | -32.68 | 16 | 13.84 | -31.98 | 0.02 | yes |
| legacy → develop | put_slice | text | 730.54 | 735.36 | +0.06 [-2.14, +1.75] | +1.15 | -0.25 | 8 | 5.91 | +0.06 | 0.02 | no |
| legacy → trial | put_slice | text | 730.54 | 706.92 | -2.65 [-6.80, -1.73] | -2.41 | -2.72 | 15 | 5.80 | -2.65 | 0.02 | no |
| develop → trial | put_slice | text | 735.36 | 706.92 | -3.54 [-5.31, -2.18] | -3.87 | -3.54 | 16 | 5.72 | -3.54 | 0.01 | no |

## 119 source bytes

| Build | Entry (B) | Writer (B) | Row clone symbol (B) | Sum (B) | Library .text (B) |
|---|---|---|---|---:|---:|
| develop | 0x747c0 (315) | 0x8a780 (604) | absent | 919 | 582288 |
| trial | 0x74790 (315) | 0x8d440 (556) | 0x8df20 (187) | 1058 | 582048 |

| Build | Labels | Work | Instructions | Stack | cmp/test | Conditional jumps | Calls | Returns |
|---|---|---|---:|---:|---:|---:|---:|---:|
| develop | null | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| develop | null | clone × 1 | 26 | 6 | 3 | 3 | 0 | 0 |
| develop | null | drop × 1 | 6 | 0 | 1 | 2 | 0 | 0 |
| develop | null | writer | 575 | 123 | 68 | 84 | 3 | 1 |
| develop | null | with C entry | 589 | 129 | 68 | 84 | 4 | 2 |
| develop | text | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| develop | text | clone × 1 | 43 | 11 | 4 | 4 | 3 | 0 |
| develop | text | drop × 1 | 17 | 0 | 2 | 3 | 2 | 0 |
| develop | text | writer | 1023 | 203 | 100 | 116 | 83 | 1 |
| develop | text | with C entry | 1037 | 209 | 100 | 116 | 84 | 2 |
| trial | null | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| trial | null | clone × 1 | 21 | 1 | 3 | 3 | 0 | 0 |
| trial | null | drop × 1 | 6 | 0 | 1 | 2 | 0 | 0 |
| trial | null | writer | 495 | 43 | 68 | 84 | 3 | 1 |
| trial | null | with C entry | 509 | 49 | 68 | 84 | 4 | 2 |
| trial | text | fixed | 63 | 27 | 4 | 4 | 3 | 1 |
| trial | text | clone × 1 | 35 | 3 | 4 | 4 | 3 | 0 |
| trial | text | drop × 1 | 17 | 0 | 2 | 3 | 2 | 0 |
| trial | text | writer | 895 | 75 | 100 | 116 | 83 | 1 |
| trial | text | with C entry | 909 | 81 | 100 | 116 | 84 | 2 |

| Build | Heap call | Control call | Entry | Writer | Loaded SHA-256 |
|---|---|---|---|---|---|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 | 3f95b6e47c7527a207b36d49031ffde543c43fc2e413b974c173c72ae267e64e |
| develop | 0x154d | 0x2231 | 0x747c0 | 0x8a780 | a70b4946443608b023d3ccf927c423862f43f1712e40cc025a0a9ec3b0c1d909 |
| trial | 0x154d | 0x2231 | 0x74790 | 0x8d440 | dea7d85e40b845382a79adae0eb0c0bb894a0259b23eb2059bd180e739b12597 |

Positive means slower on the right. Clears applies to one series.

### 119 heap series 1 (busy sibling, excluded)

2026-12-29T14:24:29Z to 2026-12-29T14:25:32Z, cpu3 100.00% busy, cpu7 95.56% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 98.36 | 81.31 | -10.05 [-21.82, -2.84] | -13.52 | -7.46 | 14 | 87.63 | -10.48 | 50.92 | no |
| legacy → trial | put_slice | null | 98.36 | 72.26 | -20.08 [-23.66, -13.32] | -22.15 | -16.07 | 14 | 88.74 | -24.57 | 53.34 | no |
| develop → trial | put_slice | null | 81.31 | 72.26 | -16.96 [-19.76, -6.49] | -16.96 | -14.24 | 13 | 68.11 | -15.37 | 53.64 | no |
| legacy → develop | put_slice | text | 1505.11 | 1500.06 | +1.12 [-7.57, +7.41] | -2.88 | +2.82 | 9 | 64.24 | +1.38 | 58.12 | no |
| legacy → trial | put_slice | text | 1505.11 | 1518.89 | -2.58 [-12.74, +8.14] | -5.54 | +0.68 | 8 | 64.24 | -2.73 | 58.22 | no |
| develop → trial | put_slice | text | 1500.06 | 1518.89 | -0.79 [-16.04, +13.41] | -8.84 | +4.15 | 8 | 40.57 | -3.07 | 58.07 | no |

### 119 heap series 2 (busy sibling, excluded)

2026-12-29T14:26:32Z to 2026-12-29T14:27:35Z, cpu3 100.00% busy, cpu7 24.98% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.74 | 43.54 | -15.47 [-17.20, -9.35] | -15.47 | -15.04 | 15 | 19.14 | -15.44 | 0.12 | no |
| legacy → trial | put_slice | null | 51.74 | 39.27 | -23.02 [-24.76, -19.01] | -21.36 | -24.80 | 16 | 19.17 | -23.50 | 0.07 | yes |
| develop → trial | put_slice | null | 43.54 | 39.27 | -8.51 [-11.88, -5.21] | -8.48 | -9.40 | 15 | 43.82 | -8.50 | 0.05 | no |
| legacy → develop | put_slice | text | 803.05 | 774.10 | -2.38 [-9.34, -0.67] | -2.09 | -3.01 | 13 | 40.26 | -2.38 | 0.66 | no |
| legacy → trial | put_slice | text | 803.05 | 750.48 | -3.29 [-17.64, -1.22] | -2.86 | -6.04 | 12 | 35.29 | -3.30 | 0.26 | no |
| develop → trial | put_slice | text | 774.10 | 750.48 | -2.01 [-4.47, -0.29] | -1.71 | -3.10 | 12 | 38.47 | -1.69 | 0.18 | no |

### 119 heap series 3 (quiet)

2026-12-29T14:29:10Z to 2026-12-29T14:30:15Z, cpu3 100.00% busy, cpu7 4.06% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.84 | 42.93 | -17.28 [-18.51, -16.50] | -17.62 | -17.28 | 16 | 4.06 | -17.28 | 0.02 | yes |
| legacy → trial | put_slice | null | 51.84 | 39.06 | -24.62 [-25.39, -24.28] | -24.71 | -24.54 | 16 | 8.86 | -24.62 | 0.02 | yes |
| develop → trial | put_slice | null | 42.93 | 39.06 | -9.16 [-9.75, -7.76] | -9.37 | -8.46 | 16 | 3.74 | -9.16 | 0.01 | yes |
| legacy → develop | put_slice | text | 746.80 | 739.70 | -0.70 [-1.55, +0.21] | -0.30 | -0.89 | 10 | 4.24 | -0.71 | 0.01 | no |
| legacy → trial | put_slice | text | 746.80 | 737.57 | -1.66 [-2.44, -0.36] | -2.13 | -0.94 | 14 | 5.10 | -1.69 | 0.02 | no |
| develop → trial | put_slice | text | 739.70 | 737.57 | -0.18 [-1.79, +0.56] | -1.20 | +0.41 | 8 | 4.74 | -0.20 | 0.02 | no |

### 119 heap series 4 (quiet)

2026-12-29T14:33:51Z to 2026-12-29T14:34:56Z, cpu3 100.00% busy, cpu7 0.99% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.81 | 42.09 | -16.93 [-17.48, -16.35] | -16.98 | -16.93 | 16 | 4.58 | -17.13 | 0.02 | yes |
| legacy → trial | put_slice | null | 50.81 | 38.34 | -24.60 [-24.84, -24.42] | -24.52 | -24.80 | 16 | 2.14 | -24.59 | 0.02 | yes |
| develop → trial | put_slice | null | 42.09 | 38.34 | -8.90 [-10.33, -8.07] | -8.50 | -9.54 | 16 | 4.58 | -8.81 | 0.02 | yes |
| legacy → develop | put_slice | text | 738.50 | 733.84 | -0.62 [-1.71, +0.07] | -1.32 | -0.33 | 11 | 4.41 | -0.74 | 0.02 | no |
| legacy → trial | put_slice | text | 738.50 | 723.79 | -1.68 [-2.46, -1.30] | -2.44 | -1.54 | 15 | 3.91 | -1.69 | 0.02 | no |
| develop → trial | put_slice | text | 733.84 | 723.79 | -0.93 [-1.56, -0.68] | -0.90 | -1.10 | 14 | 3.90 | -0.88 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-29T14:30:20Z to 2026-12-29T14:31:23Z, cpu3 100.00% busy, cpu7 4.03% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.15 | 42.17 | -17.54 [-19.31, -15.76] | -18.40 | -17.32 | 16 | 7.42 | -17.54 | 0.03 | yes |
| legacy → trial | put_slice | null | 51.15 | 38.27 | -25.12 [-25.98, -24.51] | -24.79 | -25.77 | 16 | 7.03 | -25.11 | 0.03 | yes |
| develop → trial | put_slice | null | 42.17 | 38.27 | -9.30 [-12.14, -6.75] | -8.49 | -10.23 | 14 | 8.25 | -9.29 | 0.02 | yes |
| legacy → develop | put_slice | text | 745.40 | 731.80 | -1.55 [-2.28, -0.55] | -1.86 | -0.75 | 13 | 20.68 | -1.58 | 0.03 | no |
| legacy → trial | put_slice | text | 745.40 | 728.15 | -2.87 [-4.70, -1.24] | -2.35 | -3.27 | 13 | 10.47 | -2.35 | 0.02 | no |
| develop → trial | put_slice | text | 731.80 | 728.15 | -0.98 [-4.67, +1.76] | -0.11 | -1.89 | 9 | 9.20 | -0.10 | 0.02 | no |

### 119 control series 2 (quiet)

2026-12-29T14:35:01Z to 2026-12-29T14:36:05Z, cpu3 100.00% busy, cpu7 0.86% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.08 | 41.65 | -18.12 [-18.80, -17.05] | -17.95 | -18.27 | 16 | 3.18 | -18.12 | 0.01 | yes |
| legacy → trial | put_slice | null | 51.08 | 38.12 | -25.33 [-25.78, -24.34] | -24.92 | -25.65 | 16 | 2.18 | -25.31 | 0.01 | yes |
| develop → trial | put_slice | null | 41.65 | 38.12 | -8.66 [-9.59, -7.65] | -8.29 | -8.73 | 16 | 3.41 | -8.67 | 0.01 | yes |
| legacy → develop | put_slice | text | 730.38 | 722.41 | -0.99 [-1.81, +0.25] | -0.07 | -1.07 | 11 | 7.42 | -0.99 | 0.01 | no |
| legacy → trial | put_slice | text | 730.38 | 719.26 | -1.48 [-2.18, -0.29] | -1.15 | -1.48 | 13 | 4.08 | -1.48 | 0.02 | no |
| develop → trial | put_slice | text | 722.41 | 719.26 | -0.70 [-1.29, +0.23] | -0.75 | -0.59 | 11 | 5.81 | -0.71 | 0.01 | no |

## Both quiet series

| Bytes | Caller | Label | Pair | First | Second | Result |
|---:|---|---|---|---|---|---|
| 106 | heap | null | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | heap | null | legacy → trial | gain | gain | gain |
| 106 | heap | null | develop → trial | gain | gain | gain |
| 106 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 106 | heap | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 106 | control | null | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | control | null | legacy → trial | gain | gain | gain |
| 106 | control | null | develop → trial | gain | gain | gain |
| 106 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 106 | control | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 106 | control | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | heap | null | legacy → develop | gain | gain | gain |
| 119 | heap | null | legacy → trial | gain | gain | gain |
| 119 | heap | null | develop → trial | gain | gain | gain |
| 119 | heap | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 119 | heap | text | develop → trial | inconclusive | inconclusive | inconclusive |
| 119 | control | null | legacy → develop | gain | gain | gain |
| 119 | control | null | legacy → trial | gain | gain | gain |
| 119 | control | null | develop → trial | gain | gain | gain |
| 119 | control | text | legacy → develop | inconclusive | inconclusive | inconclusive |
| 119 | control | text | legacy → trial | inconclusive | inconclusive | inconclusive |
| 119 | control | text | develop → trial | inconclusive | inconclusive | inconclusive |

# Single-row C reads without labels

A is develop and B adds the writer hint. Positive means slower on B.

## 106 reads series 1 (excluded)

2026-12-28T23:28:12Z to 2026-12-28T23:28:29Z, cpu3 100.00% busy, cpu7 10.42% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.04 | 3.42 | +11.19 [+4.59, +15.47] | +9.47 | +11.89 | 13 | 33.35 | +11.89 | 0.02 | no |

## 106 reads series 2 (excluded)

2026-12-28T23:28:55Z to 2026-12-28T23:29:12Z, cpu3 100.00% busy, cpu7 13.92% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.29 | 3.53 | +5.94 [-1.40, +14.09] | +5.69 | +8.19 | 11 | 20.95 | +5.95 | 0.03 | no |

## 106 reads series 3 (quiet)

2026-12-28T23:34:07Z to 2026-12-28T23:34:25Z, cpu3 100.00% busy, cpu7 4.29% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 2.97 | 3.31 | +10.81 [+7.69, +11.52] | +11.41 | +8.44 | 16 | 7.58 | +10.81 | 0.02 | yes |

## 106 reads series 4 (excluded)

2026-12-29T00:01:17Z to 2026-12-29T00:01:35Z, cpu3 100.00% busy, cpu7 16.40% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.04 | 3.35 | +11.03 [+5.29, +26.95] | +11.88 | +10.68 | 12 | 47.00 | +11.01 | 0.02 | no |

## 106 reads series 5 (excluded)

2026-12-29T00:01:40Z to 2026-12-29T00:01:57Z, cpu3 100.00% busy, cpu7 15.17% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.02 | 3.40 | +8.88 [+2.71, +14.26] | +8.04 | +9.65 | 13 | 29.56 | +8.89 | 0.03 | no |

## 106 reads series 6 (excluded)

2026-12-29T00:02:07Z to 2026-12-29T00:02:27Z, cpu3 100.00% busy, cpu7 28.20% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.00 | 3.44 | +11.35 [+8.09, +20.38] | +10.94 | +13.28 | 13 | 39.70 | +11.37 | 0.02 | no |

## 106 reads series 7 (quiet)

2026-12-29T00:06:17Z to 2026-12-29T00:06:35Z, cpu3 100.00% busy, cpu7 1.76% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 2.93 | 3.26 | +11.29 [+10.65, +12.16] | +11.59 | +11.00 | 16 | 5.10 | +11.29 | 0.02 | yes |

## 119 reads series 1 (excluded)

2026-12-28T23:56:20Z to 2026-12-28T23:56:38Z, cpu3 100.00% busy, cpu7 43.59% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.90 | 4.27 | +9.45 [+7.77, +13.09] | +11.28 | +8.23 | 13 | 27.86 | +9.45 | 0.01 | no |

## 119 reads series 2 (quiet)

2026-12-29T00:00:54Z to 2026-12-29T00:01:11Z, cpu3 100.00% busy, cpu7 7.26% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 2.99 | 3.29 | +10.79 [+4.61, +29.43] | +9.56 | +10.79 | 15 | 31.62 | +10.78 | 0.01 | no |

## 119 reads series 3 (excluded)

2026-12-29T00:07:31Z to 2026-12-29T00:07:48Z, cpu3 100.00% busy, cpu7 31.18% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 3.43 | 3.68 | +9.85 [+6.79, +13.51] | +9.10 | +11.27 | 13 | 33.55 | +9.83 | 0.02 | no |

## 119 reads series 4 (quiet)

2026-12-29T00:09:18Z to 2026-12-29T00:09:37Z, cpu3 100.00% busy, cpu7 2.81% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | get | null | 2.98 | 3.31 | +10.65 [+9.06, +13.76] | +8.92 | +11.33 | 14 | 28.23 | +10.64 | 0.02 | no |

## 106 pilot series 1 (excluded)

2026-12-28T23:18:29Z to 2026-12-28T23:22:53Z, cpu3 100.00% busy, cpu7 23.93% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| storage | put_by_take | null | 15.94 | 14.91 | +0.33 [-4.11, +3.86] | -1.63 | +1.04 | 9 | 22.42 | +0.33 | 0.02 | no |
| storage | put_by_take | text | 37.62 | 36.88 | -0.28 [-3.86, +13.55] | -0.43 | +2.64 | 9 | 39.09 | -0.29 | 0.03 | no |
| storage | get | null | 3.26 | 3.86 | +12.25 [+7.23, +28.22] | +12.95 | +12.16 | 13 | 31.14 | +12.34 | 0.03 | no |
| storage | get | text | 23.93 | 24.33 | +0.66 [-6.33, +8.40] | +0.66 | -1.44 | 8 | 26.80 | +0.67 | 0.01 | no |
| storage | get_vec | null | 65.60 | 56.66 | -13.04 [-17.51, -9.62] | -11.92 | -13.85 | 13 | 37.46 | -13.04 | 0.01 | no |
| storage | get_vec | text | 794.48 | 778.88 | -4.04 [-6.54, +5.24] | +6.18 | -5.99 | 11 | 27.27 | -4.05 | 0.02 | no |
| weighted | callback | null | 5.73 | 5.67 | +0.70 [-2.74, +10.26] | +1.05 | -0.81 | 9 | 32.78 | +0.24 | 0.03 | no |
| weighted | callback | text | 5.81 | 5.92 | -0.08 [-2.00, +5.11] | -0.62 | +0.34 | 10 | 23.60 | -0.08 | 0.01 | no |
| weighted | callback_vec | null | 24.74 | 24.50 | -1.66 [-13.50, +6.92] | +4.13 | -9.05 | 8 | 33.48 | -1.66 | 0.01 | no |
| weighted | callback_vec | text | 27.41 | 28.14 | +1.06 [+0.48, +2.57] | +1.39 | +0.98 | 13 | 22.56 | +0.93 | 0.01 | no |
| ids | callback | null | 4.79 | 4.36 | -1.83 [-8.53, +4.30] | -2.93 | -0.49 | 10 | 19.20 | -1.84 | 0.01 | no |
| ids | callback | text | 4.34 | 4.49 | -0.08 [-1.82, +7.76] | -0.40 | +0.60 | 8 | 18.91 | -0.08 | 0.01 | no |
| ids | callback_vec | null | 7.35 | 7.66 | +0.34 [-10.54, +3.44] | +1.04 | -0.43 | 8 | 39.17 | -0.42 | 0.01 | no |
| ids | callback_vec | text | 7.94 | 7.71 | -1.14 [-10.04, +7.64] | +0.26 | -1.22 | 8 | 46.93 | -1.14 | 0.03 | no |

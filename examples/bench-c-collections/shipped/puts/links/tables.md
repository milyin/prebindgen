# Paired 16-row slice writes

Positive means B took longer. Each row applies the rule to one series.
A probe name gives ABI, writer offset and generated (time) or direct entry.

## pins normal writer offsets 16 / 48

### pins normal 1

2026-12-28T20:11:59Z to 2026-12-28T20:12:37Z, cpu3 100.00% busy, cpu7 1.97% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.29 | 51.45 | +6.94 [+5.97, +7.49] | +7.05 | +6.70 | 16 | 6.42 | +6.94 | 0.01 | yes |
| legacy → develop | put_slice | text | 717.10 | 720.67 | +0.64 [-0.00, +1.62] | +0.74 | +0.64 | 12 | 3.31 | +0.63 | 0.02 | no |

### pins normal 2

2026-12-28T20:14:02Z to 2026-12-28T20:14:40Z, cpu3 100.00% busy, cpu7 3.81% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.96 | 52.33 | +7.01 [+6.55, +7.51] | +6.97 | +7.12 | 15 | 2.93 | +7.02 | 0.02 | yes |
| legacy → develop | put_slice | text | 724.51 | 730.69 | +0.85 [+0.42, +1.14] | +0.92 | +0.82 | 13 | 3.33 | +0.86 | 0.02 | no |

## ubuntu normal writer offsets 32 / 0

### ubuntu normal 1

2026-12-28T20:12:37Z to 2026-12-28T20:13:19Z, cpu3 100.00% busy, cpu7 0.67% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.60 | 41.99 | -16.48 [-17.41, -14.20] | -15.90 | -16.55 | 16 | 8.70 | -16.49 | 0.01 | yes |
| legacy → develop | put_slice | text | 727.95 | 719.31 | -0.92 [-1.23, +0.32] | -1.03 | -0.59 | 11 | 5.75 | -0.92 | 0.02 | no |

### ubuntu normal 2

2026-12-28T20:14:40Z to 2026-12-28T20:15:23Z, cpu3 100.00% busy, cpu7 1.13% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.48 | 42.16 | -15.97 [-17.20, -14.42] | -16.19 | -15.76 | 16 | 5.33 | -15.97 | 0.02 | yes |
| legacy → develop | put_slice | text | 727.12 | 715.60 | -1.52 [-1.90, -1.21] | -1.64 | -1.31 | 15 | 1.67 | -1.51 | 0.02 | no |

### ubuntu probe 1

2026-12-28T20:18:14Z to 2026-12-28T20:19:27Z, cpu3 100.00% busy, cpu7 0.75% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy 32 time → develop 32 time | put_slice | null | 50.43 | 50.07 | -0.63 [-0.95, -0.34] | -0.47 | -0.95 | 15 | 1.37 | -0.63 | 0.01 | no |
| legacy 32 time → develop 0 time | put_slice | null | 50.43 | 41.89 | -16.58 [-17.29, -15.10] | -16.58 | -15.73 | 16 | 5.26 | -16.58 | 0.01 | yes |
| legacy 0 time → develop 32 time | put_slice | null | 42.64 | 50.07 | +15.72 [+13.99, +18.18] | +16.45 | +15.07 | 16 | 7.28 | +15.72 | 0.01 | yes |
| legacy 0 time → develop 0 time | put_slice | null | 42.64 | 41.89 | -1.83 [-3.86, -0.10] | -2.49 | -0.68 | 12 | 7.41 | -1.83 | 0.02 | no |
| legacy 32 time → legacy 0 time | put_slice | null | 50.43 | 42.64 | -14.37 [-16.01, -12.81] | -14.66 | -13.93 | 16 | 7.28 | -14.37 | 0.01 | yes |
| develop 32 time → develop 0 time | put_slice | null | 50.07 | 41.89 | -16.43 [-16.78, -14.54] | -16.49 | -14.87 | 16 | 5.26 | -16.43 | 0.01 | yes |
| legacy 32 direct → develop 32 direct | put_slice | null | 49.78 | 49.41 | -0.69 [-0.93, -0.20] | -0.84 | -0.48 | 14 | 1.58 | -0.68 | 0.01 | no |
| legacy 32 direct → develop 0 direct | put_slice | null | 49.78 | 41.16 | -17.32 [-17.59, -16.34] | -17.51 | -17.00 | 16 | 5.29 | -17.32 | 0.02 | yes |
| legacy 0 direct → develop 32 direct | put_slice | null | 41.72 | 49.41 | +16.98 [+14.68, +18.67] | +17.48 | +16.18 | 14 | 11.40 | +17.27 | 0.02 | yes |
| legacy 0 direct → develop 0 direct | put_slice | null | 41.72 | 41.16 | -1.64 [-3.79, -0.24] | -2.57 | -0.72 | 12 | 9.35 | -1.04 | 0.04 | no |
| legacy 32 direct → legacy 0 direct | put_slice | null | 49.78 | 41.72 | -15.19 [-16.53, -12.70] | -15.76 | -14.19 | 15 | 11.40 | -15.53 | 0.03 | yes |
| develop 32 direct → develop 0 direct | put_slice | null | 49.41 | 41.16 | -16.58 [-17.00, -15.55] | -16.83 | -16.26 | 16 | 5.29 | -16.59 | 0.01 | yes |
| legacy 32 time → legacy 32 direct | put_slice | null | 50.43 | 49.78 | -1.32 [-1.66, -0.91] | -1.10 | -1.49 | 15 | 1.38 | -1.32 | 0.01 | no |
| legacy 0 time → legacy 0 direct | put_slice | null | 42.64 | 41.72 | -0.35 [-3.02, +0.70] | -0.83 | -0.35 | 10 | 8.10 | -0.88 | 0.03 | no |
| develop 32 time → develop 32 direct | put_slice | null | 50.07 | 49.41 | -1.35 [-1.81, -0.91] | -1.60 | -1.27 | 15 | 2.04 | -1.35 | 0.00 | no |
| develop 0 time → develop 0 direct | put_slice | null | 41.89 | 41.16 | -1.70 [-3.27, +0.01] | -2.15 | -1.37 | 12 | 7.03 | -1.70 | 0.02 | no |

### ubuntu probe 2

2026-12-28T20:21:36Z to 2026-12-28T20:22:48Z, cpu3 100.00% busy, cpu7 4.20% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy 32 time → develop 32 time | put_slice | null | 50.71 | 50.36 | -0.83 [-1.38, -0.50] | -1.02 | -0.75 | 14 | 19.18 | -0.82 | 0.02 | no |
| legacy 32 time → develop 0 time | put_slice | null | 50.71 | 42.81 | -16.03 [-17.79, -14.50] | -16.78 | -15.41 | 16 | 20.89 | -15.67 | 0.03 | no |
| legacy 0 time → develop 32 time | put_slice | null | 42.71 | 50.36 | +18.56 [+14.79, +19.55] | +18.72 | +17.14 | 16 | 9.42 | +17.35 | 0.02 | yes |
| legacy 0 time → develop 0 time | put_slice | null | 42.71 | 42.81 | -1.02 [-2.12, +3.57] | -1.02 | -1.06 | 11 | 11.31 | -1.02 | 0.03 | no |
| legacy 32 time → legacy 0 time | put_slice | null | 50.71 | 42.71 | -16.40 [-17.18, -13.74] | -16.47 | -15.34 | 16 | 19.46 | -16.40 | 0.03 | no |
| develop 32 time → develop 0 time | put_slice | null | 50.36 | 42.81 | -14.50 [-16.05, -12.73] | -15.79 | -13.53 | 16 | 11.18 | -14.89 | 0.03 | yes |
| legacy 32 direct → develop 32 direct | put_slice | null | 49.85 | 49.90 | -0.00 [-0.49, +0.37] | -0.25 | +0.09 | 8 | 13.22 | -0.01 | 0.01 | no |
| legacy 32 direct → develop 0 direct | put_slice | null | 49.85 | 41.74 | -16.94 [-17.67, -14.10] | -17.39 | -16.87 | 16 | 9.57 | -16.95 | 0.01 | yes |
| legacy 0 direct → develop 32 direct | put_slice | null | 41.69 | 49.90 | +19.44 [+17.34, +20.02] | +19.70 | +19.07 | 16 | 11.07 | +19.44 | 0.02 | yes |
| legacy 0 direct → develop 0 direct | put_slice | null | 41.69 | 41.74 | -0.85 [-2.64, +0.94] | -0.74 | -1.00 | 11 | 9.57 | -0.86 | 0.03 | no |
| legacy 32 direct → legacy 0 direct | put_slice | null | 49.85 | 41.69 | -16.56 [-16.81, -15.20] | -16.65 | -15.99 | 16 | 11.07 | -16.56 | 0.02 | yes |
| develop 32 direct → develop 0 direct | put_slice | null | 49.90 | 41.74 | -17.05 [-17.36, -16.20] | -17.20 | -17.01 | 16 | 9.57 | -17.04 | 0.01 | yes |
| legacy 32 time → legacy 32 direct | put_slice | null | 50.71 | 49.85 | -1.73 [-2.38, -1.28] | -1.77 | -1.73 | 15 | 20.59 | -1.73 | 0.01 | no |
| legacy 0 time → legacy 0 direct | put_slice | null | 42.71 | 41.69 | -1.93 [-4.66, +0.18] | -1.74 | -2.52 | 12 | 10.60 | -1.93 | 0.03 | no |
| develop 32 time → develop 32 direct | put_slice | null | 50.36 | 49.90 | -0.67 [-1.25, -0.09] | -0.67 | -0.72 | 13 | 9.08 | -0.58 | 0.01 | no |
| develop 0 time → develop 0 direct | put_slice | null | 42.81 | 41.74 | -2.41 [-4.46, -0.46] | -2.22 | -2.94 | 12 | 11.20 | -2.41 | 0.03 | no |

## upstream normal writer offsets 32 / 0

### upstream normal 1

2026-12-28T20:13:19Z to 2026-12-28T20:14:02Z, cpu3 100.00% busy, cpu7 3.36% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.06 | 42.08 | -17.96 [-18.52, -17.27] | -18.20 | -17.72 | 16 | 2.98 | -17.95 | 0.02 | yes |
| legacy → develop | put_slice | text | 737.14 | 730.10 | -0.78 [-1.45, -0.18] | -0.78 | -0.87 | 13 | 3.40 | -0.79 | 0.02 | no |

### upstream normal 2

2026-12-28T20:15:23Z to 2026-12-28T20:16:05Z, cpu3 100.00% busy, cpu7 1.49% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.63 | 41.45 | -17.03 [-18.40, -15.55] | -17.42 | -16.35 | 16 | 6.48 | -17.03 | 0.01 | yes |
| legacy → develop | put_slice | text | 727.06 | 717.91 | -1.13 [-2.09, -0.52] | -1.61 | -0.57 | 13 | 5.20 | -1.28 | 0.02 | no |

### upstream probe 1

2026-12-28T20:16:06Z to 2026-12-28T20:18:14Z, cpu3 100.00% busy, cpu7 0.89% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy 16 time → develop 16 time | put_slice | null | 49.12 | 48.71 | -1.22 [-2.12, +0.21] | -0.66 | -1.75 | 11 | 10.33 | -1.07 | 0.01 | no |
| legacy 16 time → develop 48 time | put_slice | null | 49.12 | 51.62 | +4.85 [+3.61, +5.88] | +5.49 | +4.25 | 14 | 9.95 | +5.09 | 0.01 | no |
| legacy 48 time → develop 16 time | put_slice | null | 52.65 | 48.71 | -7.42 [-7.71, -6.85] | -7.27 | -7.52 | 16 | 7.56 | -7.42 | 0.01 | no |
| legacy 48 time → develop 48 time | put_slice | null | 52.65 | 51.62 | -1.64 [-2.18, -1.02] | -1.64 | -1.50 | 13 | 5.19 | -1.64 | 0.02 | no |
| legacy 16 time → legacy 48 time | put_slice | null | 49.12 | 52.65 | +6.58 [+5.70, +7.55] | +7.19 | +6.29 | 15 | 8.74 | +6.78 | 0.02 | no |
| develop 16 time → develop 48 time | put_slice | null | 48.71 | 51.62 | +6.01 [+4.78, +7.14] | +5.83 | +6.40 | 15 | 9.81 | +6.01 | 0.01 | no |
| legacy 16 direct → develop 16 direct | put_slice | null | 48.08 | 48.68 | +1.08 [-0.01, +1.67] | +1.12 | +0.60 | 12 | 9.53 | +1.09 | 0.01 | no |
| legacy 16 direct → develop 48 direct | put_slice | null | 48.08 | 50.95 | +5.93 [+4.82, +6.25] | +5.96 | +5.24 | 15 | 7.25 | +5.73 | 0.04 | no |
| legacy 48 direct → develop 16 direct | put_slice | null | 51.64 | 48.68 | -5.77 [-6.94, -5.36] | -5.60 | -6.37 | 16 | 10.99 | -5.75 | 0.04 | no |
| legacy 48 direct → develop 48 direct | put_slice | null | 51.64 | 50.95 | -1.28 [-2.42, -1.01] | -1.25 | -1.28 | 14 | 11.72 | -1.28 | 0.06 | no |
| legacy 16 direct → legacy 48 direct | put_slice | null | 48.08 | 51.64 | +7.34 [+6.57, +8.13] | +7.34 | +7.55 | 16 | 10.74 | +7.33 | 0.04 | no |
| develop 16 direct → develop 48 direct | put_slice | null | 48.68 | 50.95 | +4.67 [+4.34, +4.86] | +4.63 | +4.67 | 14 | 4.04 | +4.67 | 0.04 | yes |
| legacy 16 time → legacy 16 direct | put_slice | null | 49.12 | 48.08 | -2.51 [-3.24, -1.59] | -1.94 | -2.68 | 13 | 9.70 | -2.16 | 0.01 | no |
| legacy 48 time → legacy 48 direct | put_slice | null | 52.65 | 51.64 | -1.66 [-2.23, -1.27] | -1.64 | -1.74 | 13 | 11.54 | -1.66 | 0.04 | no |
| develop 16 time → develop 16 direct | put_slice | null | 48.71 | 48.68 | -0.04 [-0.47, +0.56] | -0.21 | +0.10 | 9 | 10.19 | -0.05 | 0.01 | no |
| develop 48 time → develop 48 direct | put_slice | null | 51.62 | 50.95 | -1.35 [-1.88, -0.75] | -1.74 | -1.20 | 14 | 5.21 | -1.59 | 0.04 | no |
| legacy 32 time → develop 32 time | put_slice | null | 50.32 | 50.39 | +0.17 [-0.95, +0.89] | +0.07 | +0.32 | 9 | 1.73 | +0.16 | 0.02 | no |
| legacy 32 time → develop 0 time | put_slice | null | 50.32 | 42.16 | -15.96 [-17.09, -14.46] | -14.93 | -16.19 | 16 | 4.67 | -15.96 | 0.02 | yes |
| legacy 0 time → develop 32 time | put_slice | null | 42.06 | 50.39 | +20.08 [+17.60, +20.92] | +18.96 | +20.08 | 16 | 6.28 | +20.07 | 0.01 | yes |
| legacy 0 time → develop 0 time | put_slice | null | 42.06 | 42.16 | +0.59 [-0.82, +1.54] | +0.59 | +0.86 | 11 | 6.28 | +0.60 | 0.01 | no |
| legacy 32 time → legacy 0 time | put_slice | null | 50.32 | 42.06 | -16.48 [-17.05, -13.94] | -15.64 | -16.79 | 16 | 5.88 | -16.48 | 0.01 | yes |
| develop 32 time → develop 0 time | put_slice | null | 50.39 | 42.16 | -15.97 [-16.75, -15.04] | -15.87 | -16.23 | 16 | 6.25 | -15.96 | 0.02 | yes |
| legacy 32 direct → develop 32 direct | put_slice | null | 49.37 | 49.73 | +1.06 [+0.28, +2.13] | +0.89 | +1.24 | 15 | 11.24 | +1.04 | 0.04 | no |
| legacy 32 direct → develop 0 direct | put_slice | null | 49.37 | 41.45 | -15.87 [-16.34, -14.44] | -16.36 | -14.98 | 16 | 7.47 | -15.90 | 0.01 | yes |
| legacy 0 direct → develop 32 direct | put_slice | null | 41.89 | 49.73 | +18.70 [+15.98, +22.40] | +19.38 | +17.95 | 16 | 11.26 | +18.70 | 0.02 | yes |
| legacy 0 direct → develop 0 direct | put_slice | null | 41.89 | 41.45 | -1.31 [-2.74, +0.83] | -1.65 | -1.16 | 10 | 9.67 | -1.72 | 0.01 | no |
| legacy 32 direct → legacy 0 direct | put_slice | null | 49.37 | 41.89 | -14.28 [-16.20, -13.27] | -14.28 | -14.25 | 16 | 9.67 | -14.26 | 0.01 | yes |
| develop 32 direct → develop 0 direct | put_slice | null | 49.73 | 41.45 | -16.90 [-17.32, -15.98] | -17.26 | -16.38 | 16 | 11.67 | -17.07 | 0.02 | yes |
| legacy 32 time → legacy 32 direct | put_slice | null | 50.32 | 49.37 | -1.90 [-2.47, -1.13] | -1.96 | -1.69 | 14 | 2.63 | -1.90 | 0.03 | no |
| legacy 0 time → legacy 0 direct | put_slice | null | 42.06 | 41.89 | +0.74 [-2.33, +1.71] | -0.23 | +0.96 | 10 | 8.69 | +0.74 | 0.01 | no |
| develop 32 time → develop 32 direct | put_slice | null | 50.39 | 49.73 | -0.93 [-1.55, +0.50] | -0.82 | -1.17 | 12 | 11.67 | -0.93 | 0.03 | no |
| develop 0 time → develop 0 direct | put_slice | null | 42.16 | 41.45 | -1.41 [-3.64, +0.69] | -3.46 | -0.45 | 11 | 6.30 | -1.56 | 0.01 | no |

### upstream probe 2

2026-12-28T20:19:27Z to 2026-12-28T20:21:35Z, cpu3 100.00% busy, cpu7 2.21% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy 16 time → develop 16 time | put_slice | null | 49.12 | 48.66 | -1.06 [-1.14, -0.23] | -1.07 | -0.86 | 12 | 1.51 | -1.06 | 0.02 | no |
| legacy 16 time → develop 48 time | put_slice | null | 49.12 | 51.72 | +5.53 [+4.85, +6.73] | +5.60 | +5.53 | 16 | 3.67 | +5.53 | 0.03 | yes |
| legacy 48 time → develop 16 time | put_slice | null | 52.64 | 48.66 | -7.46 [-7.76, -7.07] | -7.52 | -7.33 | 16 | 6.25 | -7.48 | 0.01 | yes |
| legacy 48 time → develop 48 time | put_slice | null | 52.64 | 51.72 | -1.45 [-2.13, -0.00] | -1.65 | -1.45 | 12 | 4.99 | -1.46 | 0.01 | no |
| legacy 16 time → legacy 48 time | put_slice | null | 49.12 | 52.64 | +7.20 [+6.81, +7.64] | +7.20 | +7.13 | 16 | 1.51 | +7.20 | 0.01 | yes |
| develop 16 time → develop 48 time | put_slice | null | 48.66 | 51.72 | +6.63 [+5.96, +7.07] | +6.45 | +6.69 | 16 | 4.99 | +6.63 | 0.02 | yes |
| legacy 16 direct → develop 16 direct | put_slice | null | 48.04 | 48.66 | +1.33 [+1.12, +1.76] | +1.33 | +1.37 | 15 | 1.44 | +1.33 | 0.04 | no |
| legacy 16 direct → develop 48 direct | put_slice | null | 48.04 | 50.97 | +6.23 [+5.93, +6.50] | +6.23 | +6.23 | 16 | 4.39 | +6.23 | 0.01 | yes |
| legacy 48 direct → develop 16 direct | put_slice | null | 51.64 | 48.66 | -5.87 [-7.09, -5.51] | -5.77 | -6.02 | 15 | 11.62 | -5.87 | 0.02 | no |
| legacy 48 direct → develop 48 direct | put_slice | null | 51.64 | 50.97 | -1.28 [-1.95, -1.00] | -1.32 | -1.19 | 13 | 16.21 | -1.28 | 0.01 | no |
| legacy 16 direct → legacy 48 direct | put_slice | null | 48.04 | 51.64 | +7.62 [+7.45, +8.64] | +7.47 | +7.75 | 16 | 4.65 | +7.62 | 0.01 | yes |
| develop 16 direct → develop 48 direct | put_slice | null | 48.66 | 50.97 | +4.63 [+4.37, +5.02] | +4.62 | +4.63 | 15 | 8.70 | +4.64 | 0.02 | no |
| legacy 16 time → legacy 16 direct | put_slice | null | 49.12 | 48.04 | -2.28 [-2.53, -2.07] | -2.26 | -2.46 | 15 | 1.43 | -2.30 | 0.03 | yes |
| legacy 48 time → legacy 48 direct | put_slice | null | 52.64 | 51.64 | -1.68 [-2.21, -0.74] | -1.85 | -1.30 | 12 | 11.87 | -1.68 | 0.01 | no |
| develop 16 time → develop 16 direct | put_slice | null | 48.66 | 48.66 | +0.03 [-0.20, +0.40] | +0.16 | -0.03 | 10 | 1.49 | +0.03 | 0.03 | no |
| develop 48 time → develop 48 direct | put_slice | null | 51.72 | 50.97 | -1.39 [-2.05, -0.96] | -1.33 | -1.68 | 13 | 7.96 | -1.38 | 0.01 | no |
| legacy 32 time → develop 32 time | put_slice | null | 50.26 | 50.40 | +0.27 [-0.64, +1.06] | +0.23 | +0.54 | 11 | 20.53 | +0.40 | 0.01 | no |
| legacy 32 time → develop 0 time | put_slice | null | 50.26 | 42.07 | -16.47 [-16.80, -15.64] | -16.44 | -16.47 | 15 | 28.03 | -16.47 | 0.01 | no |
| legacy 0 time → develop 32 time | put_slice | null | 42.03 | 50.40 | +19.79 [+16.73, +20.80] | +20.20 | +19.42 | 16 | 8.16 | +20.13 | 0.01 | yes |
| legacy 0 time → develop 0 time | put_slice | null | 42.03 | 42.07 | +0.09 [-1.43, +1.42] | +0.83 | -0.70 | 8 | 11.11 | +0.84 | 0.01 | no |
| legacy 32 time → legacy 0 time | put_slice | null | 50.26 | 42.03 | -16.35 [-18.06, -15.02] | -16.88 | -16.10 | 16 | 22.49 | -16.40 | 0.01 | no |
| develop 32 time → develop 0 time | put_slice | null | 50.40 | 42.07 | -16.56 [-17.55, -14.60] | -15.65 | -16.77 | 15 | 5.82 | -16.56 | 0.01 | yes |
| legacy 32 direct → develop 32 direct | put_slice | null | 49.39 | 49.65 | +0.77 [+0.30, +1.32] | +1.28 | +0.45 | 14 | 2.91 | +0.77 | 0.01 | no |
| legacy 32 direct → develop 0 direct | put_slice | null | 49.39 | 41.21 | -16.22 [-17.17, -14.47] | -15.55 | -16.73 | 15 | 4.98 | -16.22 | 0.03 | yes |
| legacy 0 direct → develop 32 direct | put_slice | null | 41.77 | 49.65 | +17.45 [+10.20, +19.84] | +16.95 | +19.32 | 15 | 10.30 | +17.45 | 0.03 | yes |
| legacy 0 direct → develop 0 direct | put_slice | null | 41.77 | 41.21 | -0.69 [-4.63, +0.94] | -1.52 | -0.69 | 11 | 12.50 | -0.69 | 0.04 | no |
| legacy 32 direct → legacy 0 direct | put_slice | null | 49.39 | 41.77 | -14.13 [-16.17, -10.56] | -13.17 | -15.75 | 15 | 6.72 | -14.13 | 0.03 | yes |
| develop 32 direct → develop 0 direct | put_slice | null | 49.65 | 41.21 | -16.75 [-17.38, -15.13] | -16.80 | -16.67 | 15 | 4.97 | -16.76 | 0.03 | yes |
| legacy 32 time → legacy 32 direct | put_slice | null | 50.26 | 49.39 | -2.06 [-4.03, -1.28] | -2.66 | -1.96 | 15 | 5.93 | -2.07 | 0.01 | no |
| legacy 0 time → legacy 0 direct | put_slice | null | 42.03 | 41.77 | -0.19 [-2.42, +3.30] | +2.34 | -2.29 | 8 | 19.46 | -0.20 | 0.03 | no |
| develop 32 time → develop 32 direct | put_slice | null | 50.40 | 49.65 | -1.86 [-2.45, -1.19] | -1.55 | -1.86 | 15 | 3.04 | -1.86 | 0.01 | no |
| develop 0 time → develop 0 direct | put_slice | null | 42.07 | 41.21 | -2.06 [-4.33, -0.98] | -3.36 | -2.02 | 12 | 5.84 | -2.07 | 0.03 | no |

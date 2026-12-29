# Single-row C reads

Positive means slower on B. Clears applies to one series.

## 106 source bytes

| Build | Loop | Label | C | Getter | Inner | Drop | Total |
|---|---|---|---:|---:|---:|---:|---:|
| legacy | single | null | 12 | 22 | 33 | 8 | 75 |
| legacy | single | text | 12 | 22 | 49 | 17 | 100 |
| legacy | conditional | null | 12 | 22 | 33 | 0 | 67 |
| legacy | conditional | text | 14 | 22 | 49 | 17 | 102 |
| legacy | run | null | 12 | 22 | 33 | 0 | 67 |
| legacy | run | text | 14 | 22 | 49 | 17 | 102 |
| develop | single | null | 12 | 33 | 0 | 13 | 58 |
| develop | single | text | 12 | 50 | 0 | 22 | 84 |
| develop | conditional | null | 12 | 33 | 0 | 0 | 45 |
| develop | conditional | text | 14 | 50 | 0 | 22 | 86 |
| develop | run | null | 11 | 33 | 0 | 0 | 44 |
| develop | run | text | 13 | 50 | 0 | 22 | 85 |
| trial | single | null | 12 | 35 | 27 | 13 | 87 |
| trial | single | text | 12 | 35 | 41 | 22 | 110 |
| trial | conditional | null | 12 | 35 | 27 | 0 | 74 |
| trial | conditional | text | 14 | 35 | 41 | 22 | 112 |
| trial | run | null | 11 | 35 | 27 | 0 | 73 |
| trial | run | text | 13 | 35 | 41 | 22 | 111 |

### ID 55 series 1 (quiet)

2026-12-29T15:24:53Z to 2026-12-29T15:26:45Z, cpu3 100.00% busy, cpu7 1.43% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.21 | 4.59 | -43.89 [-44.32, -43.22] | -43.83 | -44.03 | 16 | 7.62 | -43.89 | 0.01 | yes |
| legacy → trial | get | null | 8.21 | 11.66 | +42.59 [+41.38, +43.71] | +42.50 | +42.59 | 16 | 5.24 | +42.60 | 0.01 | yes |
| develop → trial | get | null | 4.59 | 11.66 | +154.34 [+149.69, +154.89] | +154.49 | +154.03 | 16 | 4.02 | +154.35 | 0.01 | yes |
| legacy → develop | get | text | 24.90 | 21.73 | -12.60 [-14.04, -12.17] | -12.16 | -12.92 | 15 | 17.93 | -12.59 | 0.03 | no |
| legacy → trial | get | text | 24.90 | 27.38 | +9.87 [+7.52, +11.28] | +10.29 | +9.79 | 14 | 15.35 | +9.90 | 0.02 | no |
| develop → trial | get | text | 21.73 | 27.38 | +25.85 [+25.14, +26.75] | +25.10 | +26.36 | 16 | 9.07 | +25.86 | 0.02 | yes |
| legacy → develop | get_conditional | null | 7.72 | 3.00 | -61.11 [-61.43, -60.20] | -61.17 | -60.72 | 16 | 23.84 | -61.08 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.72 | 10.29 | +34.55 [+32.02, +37.77] | +34.55 | +34.46 | 16 | 7.69 | +34.68 | 0.02 | yes |
| develop → trial | get_conditional | null | 3.00 | 10.29 | +243.60 [+235.09, +246.77] | +244.35 | +243.18 | 16 | 8.05 | +243.60 | 0.01 | yes |
| legacy → develop | get_conditional | text | 25.01 | 21.67 | -13.29 [-13.57, -12.04] | -13.56 | -12.88 | 16 | 7.92 | -13.42 | 0.02 | yes |
| legacy → trial | get_conditional | text | 25.01 | 27.41 | +10.10 [+9.64, +10.59] | +9.84 | +10.27 | 16 | 4.97 | +10.10 | 0.02 | yes |
| develop → trial | get_conditional | text | 21.67 | 27.41 | +27.05 [+24.86, +27.72] | +26.70 | +27.22 | 16 | 11.62 | +27.02 | 0.02 | yes |

### ID 55 series 2 (quiet)

2026-12-29T15:28:50Z to 2026-12-29T15:30:42Z, cpu3 100.00% busy, cpu7 1.59% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.11 | 4.56 | -43.69 [-44.30, -42.97] | -43.82 | -43.41 | 16 | 2.43 | -43.68 | 0.03 | yes |
| legacy → trial | get | null | 8.11 | 11.64 | +43.62 [+41.57, +45.51] | +43.62 | +44.20 | 16 | 2.17 | +43.64 | 0.03 | yes |
| develop → trial | get | null | 4.56 | 11.64 | +154.73 [+154.02, +155.55] | +154.58 | +154.74 | 16 | 1.36 | +154.73 | 0.02 | yes |
| legacy → develop | get | text | 24.79 | 21.66 | -12.29 [-12.75, -11.74] | -12.31 | -12.28 | 16 | 4.59 | -12.29 | 0.01 | yes |
| legacy → trial | get | text | 24.79 | 27.31 | +10.17 [+9.79, +10.67] | +10.17 | +10.28 | 16 | 1.90 | +10.19 | 0.02 | yes |
| develop → trial | get | text | 21.66 | 27.31 | +26.08 [+25.30, +26.46] | +25.70 | +26.29 | 16 | 4.90 | +26.07 | 0.01 | yes |
| legacy → develop | get_conditional | null | 7.54 | 2.97 | -60.59 [-61.02, -60.44] | -60.49 | -60.74 | 16 | 5.82 | -60.59 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.54 | 10.27 | +35.82 [+34.25, +36.42] | +36.27 | +35.27 | 16 | 3.87 | +35.83 | 0.02 | yes |
| develop → trial | get_conditional | null | 2.97 | 10.27 | +245.02 [+242.95, +245.51] | +245.02 | +244.66 | 16 | 2.28 | +245.02 | 0.01 | yes |
| legacy → develop | get_conditional | text | 24.90 | 21.60 | -13.45 [-13.65, -13.17] | -13.45 | -13.45 | 14 | 1.46 | -13.45 | 0.02 | yes |
| legacy → trial | get_conditional | text | 24.90 | 27.33 | +9.62 [+9.50, +10.60] | +9.92 | +9.62 | 16 | 2.88 | +9.65 | 0.01 | yes |
| develop → trial | get_conditional | text | 21.60 | 27.33 | +26.57 [+26.11, +27.21] | +26.51 | +26.69 | 16 | 4.32 | +26.57 | 0.01 | yes |

### ID 7 series 1 (excluded)

2026-12-29T15:32:45Z to 2026-12-29T15:33:40Z, cpu3 100.00% busy, cpu7 13.07% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.47 | 3.00 | -59.46 [-60.12, -56.54] | -58.40 | -59.64 | 16 | 34.47 | -59.47 | 0.03 | yes |
| legacy → trial | get | null | 7.47 | 10.54 | +39.46 [+37.45, +41.84] | +40.16 | +39.38 | 16 | 9.43 | +39.45 | 0.02 | yes |
| develop → trial | get | null | 3.00 | 10.54 | +248.68 [+216.49, +255.05] | +236.19 | +251.94 | 16 | 31.84 | +248.68 | 0.02 | yes |
| legacy → develop | get | text | 25.23 | 22.50 | -11.03 [-13.14, -5.09] | -11.11 | -10.02 | 12 | 43.83 | -11.03 | 0.01 | no |
| legacy → trial | get | text | 25.23 | 27.88 | +10.16 [+7.41, +24.01] | +9.93 | +15.84 | 16 | 31.88 | +10.15 | 0.01 | no |
| develop → trial | get | text | 22.50 | 27.88 | +25.20 [+13.40, +27.06] | +25.98 | +23.96 | 15 | 33.94 | +25.20 | 0.01 | no |

### ID 7 series 2 (quiet)

2026-12-29T15:38:20Z to 2026-12-29T15:39:17Z, cpu3 100.00% busy, cpu7 2.43% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.33 | 2.93 | -59.97 [-60.11, -59.59] | -60.02 | -59.93 | 16 | 13.21 | -59.97 | 0.01 | yes |
| legacy → trial | get | null | 7.33 | 10.31 | +40.55 [+39.01, +41.48] | +40.50 | +41.52 | 16 | 6.38 | +40.55 | 0.01 | yes |
| develop → trial | get | null | 2.93 | 10.31 | +252.16 [+241.85, +254.37] | +251.82 | +253.23 | 16 | 17.83 | +252.20 | 0.01 | yes |
| legacy → develop | get | text | 24.73 | 21.65 | -12.57 [-14.31, -11.41] | -12.70 | -12.31 | 15 | 9.87 | -12.57 | 0.01 | yes |
| legacy → trial | get | text | 24.73 | 27.36 | +10.77 [+8.70, +12.85] | +10.28 | +11.49 | 15 | 18.58 | +10.74 | 0.01 | no |
| develop → trial | get | text | 21.65 | 27.36 | +26.59 [+25.41, +27.48] | +25.82 | +27.10 | 15 | 33.55 | +26.31 | 0.01 | no |

### ID 7 series 3 (quiet)

2026-12-29T15:40:24Z to 2026-12-29T15:41:21Z, cpu3 100.00% busy, cpu7 2.60% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.41 | 2.92 | -60.51 [-61.03, -60.18] | -60.65 | -60.51 | 16 | 9.06 | -60.45 | 0.02 | yes |
| legacy → trial | get | null | 7.41 | 10.29 | +38.56 [+37.31, +40.01] | +39.57 | +37.68 | 16 | 5.30 | +39.02 | 0.03 | yes |
| develop → trial | get | null | 2.92 | 10.29 | +250.85 [+248.01, +253.65] | +252.39 | +249.40 | 16 | 2.38 | +250.86 | 0.01 | yes |
| legacy → develop | get | text | 24.77 | 21.72 | -12.28 [-13.38, -9.67] | -13.40 | -10.06 | 15 | 8.30 | -12.29 | 0.02 | yes |
| legacy → trial | get | text | 24.77 | 27.48 | +11.41 [+10.05, +12.76] | +9.94 | +11.96 | 16 | 7.41 | +11.41 | 0.02 | yes |
| develop → trial | get | text | 21.72 | 27.48 | +26.83 [+22.69, +27.67] | +27.19 | +24.95 | 16 | 10.71 | +26.83 | 0.02 | yes |

## 119 source bytes

| Build | Loop | Label | C | Getter | Inner | Drop | Total |
|---|---|---|---:|---:|---:|---:|---:|
| legacy | single | null | 12 | 22 | 33 | 8 | 75 |
| legacy | single | text | 12 | 22 | 49 | 17 | 100 |
| legacy | conditional | null | 12 | 22 | 33 | 0 | 67 |
| legacy | conditional | text | 14 | 22 | 49 | 17 | 102 |
| legacy | run | null | 12 | 22 | 33 | 0 | 67 |
| legacy | run | text | 14 | 22 | 49 | 17 | 102 |
| develop | single | null | 12 | 33 | 0 | 13 | 58 |
| develop | single | text | 12 | 50 | 0 | 22 | 84 |
| develop | conditional | null | 12 | 33 | 0 | 0 | 45 |
| develop | conditional | text | 14 | 50 | 0 | 22 | 86 |
| develop | run | null | 11 | 33 | 0 | 0 | 44 |
| develop | run | text | 13 | 50 | 0 | 22 | 85 |
| trial | single | null | 12 | 35 | 27 | 13 | 87 |
| trial | single | text | 12 | 35 | 41 | 22 | 110 |
| trial | conditional | null | 12 | 35 | 27 | 0 | 74 |
| trial | conditional | text | 14 | 35 | 41 | 22 | 112 |
| trial | run | null | 11 | 35 | 27 | 0 | 73 |
| trial | run | text | 13 | 35 | 41 | 22 | 111 |

### ID 55 series 1 (quiet)

2026-12-29T15:26:50Z to 2026-12-29T15:28:45Z, cpu3 100.00% busy, cpu7 0.63% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.18 | 4.57 | -43.31 [-43.73, -41.32] | -43.28 | -43.31 | 16 | 13.62 | -43.41 | 0.02 | yes |
| legacy → trial | get | null | 8.18 | 11.65 | +43.36 [+42.12, +45.27] | +42.54 | +43.90 | 16 | 3.30 | +43.29 | 0.02 | yes |
| develop → trial | get | null | 4.57 | 11.65 | +154.78 [+142.12, +155.58] | +155.00 | +154.62 | 16 | 18.73 | +154.78 | 0.02 | yes |
| legacy → develop | get | text | 24.75 | 22.32 | -9.95 [-10.23, -9.33] | -9.61 | -10.17 | 16 | 3.36 | -9.96 | 0.02 | yes |
| legacy → trial | get | text | 24.75 | 27.61 | +11.44 [+10.92, +11.84] | +11.63 | +11.37 | 16 | 2.72 | +11.44 | 0.02 | yes |
| develop → trial | get | text | 22.32 | 27.61 | +23.66 [+22.61, +24.47] | +23.66 | +23.64 | 16 | 2.67 | +23.65 | 0.01 | yes |
| legacy → develop | get_conditional | null | 7.55 | 2.97 | -60.64 [-61.16, -60.48] | -60.51 | -60.80 | 16 | 3.33 | -60.64 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.55 | 10.27 | +35.23 [+33.90, +36.21] | +36.28 | +34.56 | 16 | 2.62 | +35.23 | 0.01 | yes |
| develop → trial | get_conditional | null | 2.97 | 10.27 | +245.22 [+243.82, +245.91] | +245.40 | +244.99 | 16 | 2.02 | +245.22 | 0.01 | yes |
| legacy → develop | get_conditional | text | 24.89 | 22.26 | -10.39 [-10.91, -9.92] | -10.52 | -10.39 | 16 | 1.82 | -10.40 | 0.01 | yes |
| legacy → trial | get_conditional | text | 24.89 | 27.81 | +11.72 [+10.83, +12.02] | +11.31 | +11.74 | 16 | 1.80 | +11.71 | 0.02 | yes |
| develop → trial | get_conditional | text | 22.26 | 27.81 | +24.77 [+23.92, +25.33] | +25.03 | +24.63 | 16 | 1.98 | +24.78 | 0.02 | yes |

### ID 55 series 2 (quiet)

2026-12-29T15:30:47Z to 2026-12-29T15:32:40Z, cpu3 100.00% busy, cpu7 5.73% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 8.22 | 4.66 | -41.78 [-44.28, -34.22] | -39.10 | -42.21 | 16 | 22.70 | -41.78 | 0.03 | yes |
| legacy → trial | get | null | 8.22 | 11.77 | +44.04 [+41.39, +45.79] | +43.64 | +44.65 | 16 | 17.77 | +44.04 | 0.01 | yes |
| develop → trial | get | null | 4.66 | 11.77 | +153.54 [+121.38, +158.33] | +139.06 | +154.06 | 16 | 21.53 | +151.85 | 0.03 | yes |
| legacy → develop | get | text | 24.81 | 22.42 | -9.44 [-10.04, -8.04] | -9.05 | -9.74 | 15 | 7.86 | -9.44 | 0.01 | yes |
| legacy → trial | get | text | 24.81 | 27.80 | +12.14 [+11.07, +16.43] | +12.12 | +12.14 | 16 | 12.79 | +12.14 | 0.01 | no |
| develop → trial | get | text | 22.42 | 27.80 | +24.63 [+23.26, +26.20] | +24.03 | +24.82 | 16 | 13.96 | +24.62 | 0.01 | yes |
| legacy → develop | get_conditional | null | 7.63 | 3.01 | -60.12 [-61.30, -56.80] | -59.07 | -61.12 | 16 | 18.82 | -60.12 | 0.01 | yes |
| legacy → trial | get_conditional | null | 7.63 | 10.34 | +35.94 [+30.69, +36.82] | +35.94 | +35.44 | 16 | 9.15 | +35.66 | 0.01 | yes |
| develop → trial | get_conditional | null | 3.01 | 10.34 | +238.69 [+210.37, +244.57] | +221.05 | +244.65 | 16 | 18.46 | +238.73 | 0.02 | yes |
| legacy → develop | get_conditional | text | 25.21 | 22.55 | -9.64 [-11.34, -7.89] | -10.03 | -9.07 | 15 | 16.43 | -9.64 | 0.01 | no |
| legacy → trial | get_conditional | text | 25.21 | 28.04 | +11.86 [+10.10, +14.57] | +10.25 | +14.73 | 16 | 16.06 | +11.61 | 0.04 | no |
| develop → trial | get_conditional | text | 22.55 | 28.04 | +23.81 [+21.37, +24.64] | +22.08 | +24.43 | 16 | 29.86 | +23.15 | 0.02 | no |

### ID 7 series 1 (quiet)

2026-12-29T15:39:22Z to 2026-12-29T15:40:19Z, cpu3 100.00% busy, cpu7 0.86% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.38 | 2.92 | -60.45 [-60.78, -60.10] | -60.16 | -60.81 | 16 | 4.92 | -60.46 | 0.02 | yes |
| legacy → trial | get | null | 7.38 | 10.24 | +38.21 [+37.92, +39.71] | +39.11 | +38.21 | 16 | 3.50 | +38.20 | 0.01 | yes |
| develop → trial | get | null | 2.92 | 10.24 | +252.44 [+247.27, +253.07] | +251.27 | +252.55 | 16 | 2.75 | +252.44 | 0.02 | yes |
| legacy → develop | get | text | 24.52 | 22.26 | -9.17 [-9.40, -8.63] | -9.26 | -8.87 | 16 | 1.70 | -9.16 | 0.02 | yes |
| legacy → trial | get | text | 24.52 | 28.36 | +15.89 [+15.44, +16.37] | +16.16 | +15.82 | 16 | 4.44 | +15.87 | 0.02 | yes |
| develop → trial | get | text | 22.26 | 28.36 | +27.40 [+26.78, +28.33] | +28.01 | +27.00 | 16 | 3.27 | +27.42 | 0.02 | yes |

### ID 7 series 2 (quiet)

2026-12-29T15:41:26Z to 2026-12-29T15:42:23Z, cpu3 100.00% busy, cpu7 2.60% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | get | null | 7.33 | 2.92 | -60.32 [-60.59, -59.98] | -60.28 | -60.32 | 16 | 6.60 | -60.32 | 0.01 | yes |
| legacy → trial | get | null | 7.33 | 10.33 | +39.91 [+39.31, +41.21] | +40.40 | +39.72 | 16 | 5.96 | +39.89 | 0.01 | yes |
| develop → trial | get | null | 2.92 | 10.33 | +252.33 [+250.36, +255.75] | +250.60 | +252.98 | 16 | 4.53 | +252.34 | 0.02 | yes |
| legacy → develop | get | text | 24.68 | 22.39 | -9.22 [-10.48, -8.31] | -9.27 | -9.22 | 15 | 19.87 | -9.35 | 0.03 | no |
| legacy → trial | get | text | 24.68 | 28.42 | +15.00 [+14.10, +16.01] | +15.59 | +14.48 | 16 | 21.32 | +14.73 | 0.04 | no |
| develop → trial | get | text | 22.39 | 28.42 | +26.34 [+25.19, +27.52] | +26.34 | +26.06 | 16 | 19.87 | +26.09 | 0.04 | yes |

## Both quiet series

| Bytes | ID | Loop | Label | Pair | First | Second | Result |
|---:|---:|---|---|---|---|---|---|
| 106 | 55 | get | null | legacy → develop | gain | gain | gain |
| 106 | 55 | get | null | legacy → trial | loss | loss | loss |
| 106 | 55 | get | null | develop → trial | loss | loss | loss |
| 106 | 55 | get | text | legacy → develop | inconclusive | gain | inconclusive |
| 106 | 55 | get | text | legacy → trial | inconclusive | loss | inconclusive |
| 106 | 55 | get | text | develop → trial | loss | loss | loss |
| 106 | 55 | get_conditional | null | legacy → develop | gain | gain | gain |
| 106 | 55 | get_conditional | null | legacy → trial | loss | loss | loss |
| 106 | 55 | get_conditional | null | develop → trial | loss | loss | loss |
| 106 | 55 | get_conditional | text | legacy → develop | gain | gain | gain |
| 106 | 55 | get_conditional | text | legacy → trial | loss | loss | loss |
| 106 | 55 | get_conditional | text | develop → trial | loss | loss | loss |
| 106 | 7 | get | null | legacy → develop | gain | gain | gain |
| 106 | 7 | get | null | legacy → trial | loss | loss | loss |
| 106 | 7 | get | null | develop → trial | loss | loss | loss |
| 106 | 7 | get | text | legacy → develop | gain | gain | gain |
| 106 | 7 | get | text | legacy → trial | inconclusive | loss | inconclusive |
| 106 | 7 | get | text | develop → trial | inconclusive | loss | inconclusive |
| 119 | 55 | get | null | legacy → develop | gain | gain | gain |
| 119 | 55 | get | null | legacy → trial | loss | loss | loss |
| 119 | 55 | get | null | develop → trial | loss | loss | loss |
| 119 | 55 | get | text | legacy → develop | gain | gain | gain |
| 119 | 55 | get | text | legacy → trial | loss | inconclusive | inconclusive |
| 119 | 55 | get | text | develop → trial | loss | loss | loss |
| 119 | 55 | get_conditional | null | legacy → develop | gain | gain | gain |
| 119 | 55 | get_conditional | null | legacy → trial | loss | loss | loss |
| 119 | 55 | get_conditional | null | develop → trial | loss | loss | loss |
| 119 | 55 | get_conditional | text | legacy → develop | gain | inconclusive | inconclusive |
| 119 | 55 | get_conditional | text | legacy → trial | loss | inconclusive | inconclusive |
| 119 | 55 | get_conditional | text | develop → trial | loss | inconclusive | inconclusive |
| 119 | 7 | get | null | legacy → develop | gain | gain | gain |
| 119 | 7 | get | null | legacy → trial | loss | loss | loss |
| 119 | 7 | get | null | develop → trial | loss | loss | loss |
| 119 | 7 | get | text | legacy → develop | gain | inconclusive | inconclusive |
| 119 | 7 | get | text | legacy → trial | loss | inconclusive | inconclusive |
| 119 | 7 | get | text | develop → trial | loss | loss | loss |

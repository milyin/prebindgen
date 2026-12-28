# Diagnostic calls at opposite offsets

### Series 1, offset 32 vs offset 0

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| generated, develop 32 vs legacy 0 | put_by_read | null | 10.80 | 11.08 | +1.84 [-2.63, +2.87] | -0.64 | +2.42 | 11 | 21.38 | +1.82 | 0.03 | no |
| direct, develop 32 vs legacy 0 | put_by_read | null | 10.24 | 11.00 | +6.99 [+4.97, +8.01] | +7.08 | +6.14 | 15 | 15.51 | +6.99 | 0.01 | no |
| generated, legacy 32 vs develop 0 | put_by_read | null | 10.83 | 11.11 | +1.17 [+0.66, +3.22] | +2.65 | +1.07 | 14 | 12.86 | +1.17 | 0.01 | no |
| direct, legacy 32 vs develop 0 | put_by_read | null | 10.33 | 10.94 | +4.67 [+2.78, +6.70] | +3.54 | +5.29 | 13 | 9.71 | +4.68 | 0.01 | no |

### Series 2, offset 32 vs offset 0

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| generated, develop 32 vs legacy 0 | put_by_read | null | 11.12 | 11.74 | +7.74 [-14.36, +23.42] | -8.27 | +24.86 | 11 | 58.01 | +4.13 | 10.36 | no |
| direct, develop 32 vs legacy 0 | put_by_read | null | 10.67 | 11.84 | +3.80 [-6.65, +19.76] | -6.94 | +10.71 | 10 | 76.50 | +3.82 | 19.62 | no |
| generated, legacy 32 vs develop 0 | put_by_read | null | 11.57 | 16.36 | +4.92 [-5.67, +35.97] | +11.02 | +0.56 | 10 | 53.47 | +4.93 | 15.49 | no |
| direct, legacy 32 vs develop 0 | put_by_read | null | 10.54 | 14.26 | +17.22 [+4.95, +28.57] | +12.17 | +24.75 | 15 | 49.04 | +17.37 | 25.43 | no |

### Series 3, offset 32 vs offset 0

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| generated, develop 32 vs legacy 0 | put_by_read | null | 10.72 | 10.99 | +2.28 [-0.76, +3.72] | +2.73 | +2.20 | 11 | 22.17 | +2.28 | 0.01 | no |
| direct, develop 32 vs legacy 0 | put_by_read | null | 10.22 | 10.71 | +5.00 [+2.09, +9.16] | +3.97 | +5.00 | 12 | 34.75 | +5.00 | 0.01 | no |
| generated, legacy 32 vs develop 0 | put_by_read | null | 10.81 | 10.92 | +3.08 [-0.69, +5.29] | +4.81 | -0.18 | 11 | 13.06 | +3.09 | 0.02 | no |
| direct, legacy 32 vs develop 0 | put_by_read | null | 10.29 | 10.99 | +5.56 [+3.98, +8.91] | +5.42 | +8.62 | 14 | 13.13 | +5.56 | 0.02 | no |

### Series 4, offset 32 vs offset 0

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| generated, develop 32 vs legacy 0 | put_by_read | null | 10.65 | 10.95 | +3.03 [+1.88, +3.57] | +3.10 | +2.80 | 13 | 11.66 | +3.02 | 0.02 | no |
| direct, develop 32 vs legacy 0 | put_by_read | null | 10.25 | 10.72 | +4.71 [+2.43, +6.15] | +4.65 | +4.71 | 14 | 9.99 | +4.73 | 0.03 | no |
| generated, legacy 32 vs develop 0 | put_by_read | null | 10.80 | 11.00 | +1.34 [+0.26, +3.16] | +2.07 | +0.98 | 12 | 10.91 | +1.33 | 0.02 | no |
| direct, legacy 32 vs develop 0 | put_by_read | null | 10.23 | 10.77 | +4.94 [+3.72, +8.91] | +5.39 | +4.94 | 16 | 10.67 | +4.93 | 0.02 | no |

### Series 5, offset 32 vs offset 0

| Comparison | Call | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| generated, develop 32 vs legacy 0 | put_by_read | null | 10.88 | 11.04 | +1.68 [-2.35, +3.17] | +2.00 | -0.37 | 10 | 11.93 | +1.67 | 0.02 | no |
| direct, develop 32 vs legacy 0 | put_by_read | null | 10.32 | 10.79 | +5.20 [+3.98, +6.34] | +4.76 | +6.14 | 14 | 5.36 | +5.21 | 0.02 | no |
| generated, legacy 32 vs develop 0 | put_by_read | null | 10.81 | 10.88 | +1.28 [+0.47, +1.72] | +0.70 | +1.43 | 13 | 3.93 | +1.28 | 0.02 | no |
| direct, legacy 32 vs develop 0 | put_by_read | null | 10.28 | 10.73 | +4.48 [+3.91, +5.13] | +4.11 | +4.78 | 14 | 4.34 | +4.48 | 0.02 | yes |

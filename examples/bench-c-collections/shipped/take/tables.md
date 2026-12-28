## Series 1

cpu7 3.43% busy during launches, 1 waits, 0 ends with Java or build activity

| Loop | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| repeated | null | 13.75 | 13.58 | -2.07 [-4.91, -0.61] | -1.19 | -3.00 | 13 | 7.74 | -2.07 | 0.02 | no |
| repeated | text | 44.01 | 32.02 | -27.13 [-28.52, -25.06] | -27.13 | -26.16 | 16 | 10.20 | -27.12 | 0.02 | yes |
| fresh | null | 17.11 | 13.60 | -20.17 [-20.91, -19.03] | -20.38 | -19.68 | 16 | 10.69 | -20.17 | 0.02 | yes |
| fresh | text | 44.49 | 32.47 | -27.11 [-28.67, -25.76] | -26.14 | -27.72 | 16 | 10.59 | -27.11 | 0.03 | yes |

## Series 2

cpu7 2.43% busy during launches, 5 waits, 0 ends with Java or build activity

| Loop | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Noise % | CPU % | Off CPU p90 % | Clears |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| repeated | null | 13.45 | 13.47 | -0.24 [-1.39, +0.76] | -0.70 | +0.81 | 9 | 15.90 | -0.23 | 0.02 | no |
| repeated | text | 43.62 | 31.62 | -27.35 [-27.64, -27.05] | -27.40 | -27.26 | 16 | 3.85 | -27.35 | 0.02 | yes |
| fresh | null | 17.00 | 13.44 | -20.05 [-20.84, -19.06] | -20.12 | -20.05 | 15 | 5.11 | -20.03 | 0.04 | yes |
| fresh | text | 43.90 | 31.94 | -27.39 [-28.22, -26.76] | -26.91 | -27.67 | 16 | 5.88 | -27.33 | 0.02 | yes |

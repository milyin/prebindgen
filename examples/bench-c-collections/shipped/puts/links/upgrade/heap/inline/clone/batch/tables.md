# Batch, borrowed write and output slot measurements

## 106 source bytes

| Build | Loaded SHA-256 | Batch | Borrow | Update | Live | Vacant |
|---|---|---|---|---|---|---|
| legacy | 0fc98e991b39252433f1a1586450c252b82c7e0f838bbb9ff2cb6323ada4993a | 0x15630 (499) | 0x14d70 (452) | 0x152a0 (481) | 0x15080 (295) | 0x151b0 (231) |
| develop | eba6c0123923d3e1ec57173c3779135ed5b97497cb3b5ed2696510635f1dcd28 | 0x78f80 (499) | 0x8a990 (452) | 0x8aec0 (15) | 0x8aca0 (295) | 0x8add0 (231) |
| trial | 6f0f7c4b4c368ddeedb91a1cb82c85dbfa22a59f5a42dd2005ef4b147d98a604 | 0x78f60 (440) | 0x8a900 (420) | 0x8adf0 (15) | 0x8abf0 (290) | 0x8ad20 (208) |

## 119 source bytes

| Build | Loaded SHA-256 | Batch | Borrow | Update | Live | Vacant |
|---|---|---|---|---|---|---|
| legacy | fb3d4975aa9ed855f4c61437b71eec2b9223b2f0f8f24f50192087ca71739bc9 | 0x15640 (499) | 0x14d80 (452) | 0x152b0 (481) | 0x15090 (295) | 0x151c0 (231) |
| develop | c91f06499d77abccd54e7fe1553fcc6633ae4da7211af5a5f18a9a856c660871 | 0x78fd0 (499) | 0x8a9e0 (452) | 0x8af10 (15) | 0x8acf0 (295) | 0x8ae20 (231) |
| trial | deb142ae7707d654a75a53460be50b0f09b10f756bfa2348b19fc9adbeb8e561 | 0x78fb0 (440) | 0x8a950 (420) | 0x8ae40 (15) | 0x8ac40 (290) | 0x8ad70 (208) |

## Direct comparisons

B is the inline trial. Positive is slower. Clears applies to one attempt.

### 106 batch series 1 (quiet)

2026-12-29T17:30:34Z to 2026-12-29T17:31:39Z, cpu3 100.00% busy, cpu7 5.07% busy

[Timings](archive/106/batch/1/samples.csv) · [Counts](archive/106/batch/1/counts.csv) · [Host and hashes](archive/106/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 91.44 | 48.02 | -47.90 [-48.69, -47.06] | -47.04 | -48.48 | 16 | 10.95 | -47.89 | 0.01 | yes |
| develop → trial | get_vec | null | 61.78 | 48.02 | -21.64 [-22.96, -20.90] | -20.65 | -23.35 | 16 | 10.74 | -21.64 | 0.01 | yes |
| legacy → trial | get_vec | text | 749.11 | 724.12 | -3.30 [-5.21, -1.27] | -1.03 | -4.73 | 13 | 8.24 | -3.30 | 0.02 | no |
| develop → trial | get_vec | text | 742.71 | 724.12 | -2.50 [-3.22, -1.41] | -2.32 | -2.72 | 13 | 9.35 | -2.50 | 0.01 | no |

### 106 batch series 2 (quiet)

2026-12-29T17:54:07Z to 2026-12-29T17:55:15Z, cpu3 100.00% busy, cpu7 1.78% busy

[Timings](archive/106/batch/2/samples.csv) · [Counts](archive/106/batch/2/counts.csv) · [Host and hashes](archive/106/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 90.40 | 47.20 | -47.93 [-48.93, -47.72] | -48.01 | -47.91 | 16 | 7.91 | -47.93 | 0.02 | yes |
| develop → trial | get_vec | null | 60.70 | 47.20 | -22.35 [-22.82, -21.27] | -22.82 | -22.21 | 16 | 5.34 | -22.35 | 0.02 | yes |
| legacy → trial | get_vec | text | 742.12 | 712.52 | -4.28 [-4.91, -3.36] | -4.71 | -3.53 | 14 | 6.69 | -4.29 | 0.03 | no |
| develop → trial | get_vec | text | 731.35 | 712.52 | -3.08 [-4.06, -1.78] | -3.87 | -2.15 | 14 | 7.10 | -3.08 | 0.02 | no |

### 119 batch interruption after series 10 (excluded)

Empty timing file created at 2026-12-29T18:02:45.146446+00:00. Only allocation counts survived.

### 119 batch series 1 (excluded)

2026-12-29T17:31:49Z to 2026-12-29T17:32:49Z, cpu3 100.00% busy, cpu7 12.45% busy

[Timings](archive/119/batch/1/samples.csv) · [Counts](archive/119/batch/1/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 96.39 | 62.27 | -35.22 [-40.54, -34.91] | -35.59 | -35.20 | 16 | 18.12 | -35.22 | 0.01 | yes |
| develop → trial | get_vec | null | 60.11 | 62.27 | +3.16 [+1.78, +7.31] | +2.55 | +3.60 | 13 | 27.89 | +3.18 | 0.01 | no |
| legacy → trial | get_vec | text | 762.78 | 739.74 | -2.69 [-9.67, -1.89] | -3.67 | -2.37 | 13 | 34.31 | -2.69 | 0.02 | no |
| develop → trial | get_vec | text | 760.39 | 739.74 | -2.42 [-6.17, -1.15] | -2.54 | -2.17 | 15 | 27.06 | -2.43 | 0.05 | no |

### 119 batch series 2 (excluded)

2026-12-29T17:33:14Z to 2026-12-29T17:34:12Z, cpu3 100.00% busy, cpu7 17.06% busy

[Timings](archive/119/batch/2/samples.csv) · [Counts](archive/119/batch/2/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 96.35 | 62.08 | -36.91 [-46.00, -35.23] | -36.51 | -40.55 | 16 | 28.53 | -36.93 | 0.03 | yes |
| develop → trial | get_vec | null | 62.14 | 62.08 | +2.45 [+0.37, +3.43] | +3.11 | +1.99 | 12 | 16.37 | +1.99 | 0.02 | no |
| legacy → trial | get_vec | text | 772.02 | 754.67 | -3.52 [-6.98, -2.49] | -3.40 | -5.07 | 15 | 15.81 | -3.52 | 0.03 | no |
| develop → trial | get_vec | text | 767.64 | 754.67 | -2.43 [-9.66, +0.80] | -3.96 | -1.91 | 11 | 23.00 | -2.02 | 0.03 | no |

### 119 batch series 3 (excluded)

2026-12-29T17:34:42Z to 2026-12-29T17:35:38Z, cpu3 100.00% busy, cpu7 11.33% busy

[Timings](archive/119/batch/3/samples.csv) · [Counts](archive/119/batch/3/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 97.26 | 62.65 | -35.21 [-37.00, -34.74] | -35.98 | -34.94 | 16 | 29.59 | -35.21 | 0.02 | yes |
| develop → trial | get_vec | null | 61.19 | 62.65 | +2.33 [+1.17, +4.64] | +3.29 | +2.03 | 13 | 28.97 | +2.33 | 0.02 | no |
| legacy → trial | get_vec | text | 769.47 | 760.34 | -1.56 [-4.49, +1.31] | -1.14 | -1.99 | 11 | 18.09 | -1.56 | 0.02 | no |
| develop → trial | get_vec | text | 777.10 | 760.34 | -1.63 [-3.57, +0.82] | -1.58 | -1.84 | 11 | 20.64 | -1.63 | 0.02 | no |

### 119 batch series 4 (excluded)

2026-12-29T17:35:48Z to 2026-12-29T17:36:49Z, cpu3 100.00% busy, cpu7 28.03% busy

[Timings](archive/119/batch/4/samples.csv) · [Counts](archive/119/batch/4/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 95.96 | 62.37 | -35.90 [-42.17, -34.58] | -41.08 | -35.09 | 16 | 36.85 | -35.91 | 3.29 | no |
| develop → trial | get_vec | null | 62.69 | 62.37 | +0.92 [-7.59, +4.88] | -0.20 | +2.90 | 9 | 17.08 | +1.87 | 13.28 | no |
| legacy → trial | get_vec | text | 759.65 | 751.28 | -2.51 [-9.38, -0.89] | -6.84 | -2.09 | 12 | 46.18 | -2.51 | 0.32 | no |
| develop → trial | get_vec | text | 746.64 | 751.28 | -1.78 [-3.06, +3.90] | -1.88 | -1.59 | 11 | 48.65 | -2.23 | 1.92 | no |

### 119 batch series 5 (excluded)

2026-12-29T17:37:09Z to 2026-12-29T17:38:07Z, cpu3 100.00% busy, cpu7 96.58% busy

[Timings](archive/119/batch/5/samples.csv) · [Counts](archive/119/batch/5/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 274.16 | 149.49 | -38.03 [-52.61, -35.10] | -36.11 | -48.08 | 16 | 53.15 | -46.22 | 61.74 | no |
| develop → trial | get_vec | null | 174.55 | 149.49 | +3.00 [-15.13, +18.71] | +5.23 | +0.43 | 9 | 89.88 | -3.41 | 60.72 | no |
| legacy → trial | get_vec | text | 2566.68 | 2293.51 | +7.15 [-25.55, +17.51] | +14.61 | -14.68 | 9 | 53.20 | -5.78 | 59.93 | no |
| develop → trial | get_vec | text | 2336.20 | 2293.51 | +4.18 [-20.34, +11.97] | +3.93 | +4.18 | 9 | 83.05 | -4.50 | 62.92 | no |

### 119 batch series 6 (excluded)

2026-12-29T17:39:57Z to 2026-12-29T17:40:55Z, cpu3 100.00% busy, cpu7 97.78% busy

[Timings](archive/119/batch/6/samples.csv) · [Counts](archive/119/batch/6/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 253.71 | 159.97 | -41.52 [-46.25, -32.81] | -41.66 | -38.26 | 15 | 102.10 | -44.71 | 56.04 | no |
| develop → trial | get_vec | null | 137.31 | 159.97 | +11.14 [-6.04, +25.46] | -4.62 | +19.44 | 10 | 67.38 | -0.34 | 59.57 | no |
| legacy → trial | get_vec | text | 2358.64 | 2368.31 | -0.29 [-20.04, +16.91] | +3.14 | -7.70 | 8 | 55.39 | -9.56 | 58.91 | no |
| develop → trial | get_vec | text | 2205.75 | 2368.31 | +2.16 [-11.76, +21.91] | -7.58 | +10.19 | 9 | 88.85 | -4.21 | 61.92 | no |

### 119 batch series 7 (excluded)

2026-12-29T17:44:56Z to 2026-12-29T17:45:56Z, cpu3 100.00% busy, cpu7 16.18% busy

[Timings](archive/119/batch/7/samples.csv) · [Counts](archive/119/batch/7/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 96.10 | 61.50 | -35.36 [-37.97, -33.30] | -37.05 | -35.13 | 16 | 31.52 | -35.36 | 0.01 | yes |
| develop → trial | get_vec | null | 60.67 | 61.50 | +2.68 [-1.03, +4.07] | +3.44 | +2.30 | 11 | 31.95 | +2.69 | 0.01 | no |
| legacy → trial | get_vec | text | 763.79 | 763.48 | -2.17 [-4.57, +5.52] | -3.26 | -1.58 | 10 | 34.85 | -2.16 | 0.02 | no |
| develop → trial | get_vec | text | 763.96 | 763.48 | -0.59 [-3.27, +4.47] | +3.63 | -2.55 | 9 | 35.34 | -0.60 | 0.02 | no |

### 119 batch series 8 (excluded)

2026-12-29T17:46:31Z to 2026-12-29T17:47:31Z, cpu3 100.00% busy, cpu7 31.81% busy

[Timings](archive/119/batch/8/samples.csv) · [Counts](archive/119/batch/8/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 105.80 | 62.73 | -37.25 [-46.33, -35.65] | -36.05 | -42.81 | 16 | 52.50 | -37.24 | 0.01 | no |
| develop → trial | get_vec | null | 62.17 | 62.73 | +2.03 [-7.00, +4.93] | +2.03 | +2.89 | 11 | 55.93 | +2.04 | 0.03 | no |
| legacy → trial | get_vec | text | 787.41 | 758.85 | -3.77 [-6.31, -2.02] | -3.03 | -6.24 | 15 | 21.66 | -3.61 | 0.03 | no |
| develop → trial | get_vec | text | 804.51 | 758.85 | -1.67 [-8.69, +0.17] | -0.85 | -4.21 | 11 | 41.00 | -1.67 | 0.03 | no |

### 119 batch series 9 (excluded)

2026-12-29T17:49:56Z to 2026-12-29T17:50:57Z, cpu3 100.00% busy, cpu7 19.03% busy

[Timings](archive/119/batch/9/samples.csv) · [Counts](archive/119/batch/9/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 100.01 | 62.32 | -38.00 [-49.47, -36.13] | -37.18 | -45.43 | 16 | 45.26 | -37.39 | 0.87 | no |
| develop → trial | get_vec | null | 61.16 | 62.32 | -1.20 [-3.82, +2.20] | +1.35 | -1.90 | 9 | 38.54 | -1.59 | 0.05 | no |
| legacy → trial | get_vec | text | 760.69 | 751.30 | -2.95 [-6.37, +3.12] | -4.67 | -2.26 | 11 | 41.04 | -2.96 | 0.02 | no |
| develop → trial | get_vec | text | 751.87 | 751.30 | -2.14 [-4.28, +6.15] | -2.49 | -1.67 | 11 | 40.07 | -2.14 | 0.02 | no |

### 119 batch series 10 (quiet)

2026-12-29T17:51:07Z to 2026-12-29T17:52:07Z, cpu3 100.00% busy, cpu7 9.93% busy

[Timings](archive/119/batch/10/samples.csv) · [Counts](archive/119/batch/10/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 95.05 | 61.66 | -35.07 [-36.01, -34.19] | -35.88 | -34.76 | 16 | 22.98 | -35.07 | 0.03 | yes |
| develop → trial | get_vec | null | 59.57 | 61.66 | +4.11 [+1.92, +5.98] | +5.16 | +2.70 | 13 | 33.24 | +4.11 | 0.03 | no |
| legacy → trial | get_vec | text | 756.41 | 748.28 | -2.29 [-4.96, -0.99] | -2.99 | -1.77 | 12 | 49.13 | -2.30 | 0.04 | no |
| develop → trial | get_vec | text | 753.95 | 748.28 | -1.89 [-3.86, -0.17] | -1.89 | -1.86 | 13 | 37.45 | -1.04 | 0.03 | no |

### 119 batch series 11 (quiet)

2026-12-29T18:10:46Z to 2026-12-29T18:11:45Z, cpu3 100.00% busy, cpu7 5.83% busy

[Timings](archive/119/batch/11/samples.csv) · [Counts](archive/119/batch/11/counts.csv) · [Host and hashes](archive/119/batch/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_vec | null | 97.42 | 62.31 | -35.33 [-37.50, -34.80] | -37.27 | -34.86 | 16 | 10.59 | -35.14 | 0.02 | yes |
| develop → trial | get_vec | null | 61.05 | 62.31 | +1.39 [-0.21, +5.17] | +1.32 | +1.90 | 11 | 10.71 | +1.39 | 0.03 | no |
| legacy → trial | get_vec | text | 762.26 | 746.40 | -1.73 [-4.18, +3.33] | -2.43 | +0.70 | 10 | 21.93 | -2.26 | 0.02 | no |
| develop → trial | get_vec | text | 752.03 | 746.40 | +1.43 [-2.10, +5.41] | -2.33 | +3.82 | 9 | 24.06 | +1.42 | 0.02 | no |

### 106 writes series 1 (quiet)

2026-12-29T18:12:00Z to 2026-12-29T18:13:43Z, cpu3 100.00% busy, cpu7 8.97% busy

[Timings](archive/106/writes/1/samples.csv) · [Counts](archive/106/writes/1/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 12.82 | 11.08 | -14.24 [-15.79, -13.10] | -14.24 | -13.90 | 16 | 18.76 | -14.25 | 0.01 | no |
| develop → trial | put_by_read | null | 12.59 | 11.08 | -12.55 [-16.03, -10.89] | -12.55 | -12.39 | 16 | 23.98 | -12.55 | 0.02 | no |
| legacy → trial | put_by_read | text | 32.02 | 30.69 | -5.84 [-10.84, -3.04] | -8.05 | -5.31 | 13 | 51.92 | -5.82 | 0.01 | no |
| develop → trial | put_by_read | text | 31.01 | 30.69 | -0.98 [-5.06, +1.86] | -1.71 | +0.17 | 11 | 61.89 | -0.98 | 0.02 | no |
| legacy → trial | put_by_read_and_update | null | 12.95 | 11.52 | -11.98 [-14.64, -8.71] | -11.07 | -12.95 | 15 | 17.13 | -11.98 | 0.01 | no |
| develop → trial | put_by_read_and_update | null | 12.28 | 11.52 | -7.69 [-10.37, -4.81] | -7.90 | -6.46 | 15 | 14.77 | -7.27 | 0.02 | no |
| legacy → trial | put_by_read_and_update | text | 31.75 | 31.11 | -2.55 [-4.86, +0.15] | -2.52 | -2.55 | 12 | 24.10 | -2.55 | 0.03 | no |
| develop → trial | put_by_read_and_update | text | 31.36 | 31.11 | -2.73 [-5.07, +0.20] | -3.24 | -2.15 | 11 | 35.17 | -2.73 | 0.01 | no |

### 106 writes series 2 (excluded)

2026-12-29T19:10:57Z to 2026-12-29T19:12:40Z, cpu3 100.00% busy, cpu7 15.80% busy

[Timings](archive/106/writes/2/samples.csv) · [Counts](archive/106/writes/2/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 12.87 | 10.98 | -14.74 [-15.67, -14.27] | -14.98 | -14.48 | 14 | 6.72 | -14.74 | 0.01 | yes |
| develop → trial | put_by_read | null | 12.53 | 10.98 | -12.64 [-13.86, -11.63] | -13.23 | -12.33 | 15 | 27.54 | -12.63 | 0.01 | no |
| legacy → trial | put_by_read | text | 31.37 | 30.09 | -4.41 [-5.17, -3.04] | -4.07 | -4.70 | 14 | 13.47 | -4.41 | 0.02 | no |
| develop → trial | put_by_read | text | 30.45 | 30.09 | -0.76 [-1.43, +1.97] | -0.80 | -0.51 | 9 | 39.82 | -0.76 | 0.02 | no |
| legacy → trial | put_by_read_and_update | null | 13.11 | 11.67 | -11.61 [-12.90, -10.00] | -10.10 | -12.64 | 15 | 10.22 | -11.61 | 0.06 | yes |
| develop → trial | put_by_read_and_update | null | 12.58 | 11.67 | -7.48 [-12.15, -6.31] | -8.08 | -7.48 | 15 | 17.41 | -7.13 | 1.04 | no |
| legacy → trial | put_by_read_and_update | text | 31.27 | 30.66 | -2.49 [-5.08, +0.77] | -2.49 | -2.33 | 11 | 17.10 | -2.51 | 0.48 | no |
| develop → trial | put_by_read_and_update | text | 30.93 | 30.66 | -1.42 [-2.39, +2.03] | -2.05 | -0.12 | 11 | 16.84 | -1.44 | 0.06 | no |

### 106 writes series 3 (excluded)

2026-12-29T19:13:30Z to 2026-12-29T19:15:29Z, cpu3 100.00% busy, cpu7 90.74% busy

[Timings](archive/106/writes/3/samples.csv) · [Counts](archive/106/writes/3/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 61.02 | 47.45 | -16.19 [-28.59, -10.25] | -17.86 | -15.52 | 13 | 74.39 | -14.45 | 80.99 | no |
| develop → trial | put_by_read | null | 46.39 | 47.45 | -17.28 [-26.49, -11.60] | -11.81 | -22.55 | 14 | 93.10 | -10.80 | 80.10 | no |
| legacy → trial | put_by_read | text | 137.90 | 154.80 | -5.02 [-13.75, +13.06] | +4.09 | -7.29 | 9 | 74.91 | -6.22 | 79.07 | no |
| develop → trial | put_by_read | text | 126.65 | 154.80 | +5.07 [-5.98, +25.02] | +11.91 | +5.07 | 9 | 68.86 | -3.20 | 79.27 | no |
| legacy → trial | put_by_read_and_update | null | 69.76 | 60.53 | -11.39 [-26.38, +2.88] | -18.14 | -5.47 | 11 | 59.36 | -15.89 | 79.03 | no |
| develop → trial | put_by_read_and_update | null | 59.14 | 60.53 | -14.51 [-23.44, -8.84] | -13.63 | -14.51 | 13 | 59.36 | -13.99 | 78.96 | no |
| legacy → trial | put_by_read_and_update | text | 109.14 | 112.59 | +8.52 [-0.84, +29.21] | +8.36 | +14.26 | 11 | 86.76 | -4.29 | 73.05 | no |
| develop → trial | put_by_read_and_update | text | 133.18 | 112.59 | -9.32 [-20.86, +2.93] | +1.09 | -14.87 | 11 | 110.83 | -2.69 | 75.47 | no |

### 106 writes series 4 (excluded)

2026-12-29T19:23:29Z to 2026-12-29T19:25:20Z, cpu3 100.00% busy, cpu7 74.67% busy

[Timings](archive/106/writes/4/samples.csv) · [Counts](archive/106/writes/4/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 23.07 | 19.47 | -14.25 [-15.97, +3.42] | +0.09 | -16.56 | 11 | 43.48 | -14.60 | 54.83 | no |
| develop → trial | put_by_read | null | 21.98 | 19.47 | -10.05 [-14.66, -2.82] | -5.06 | -11.04 | 12 | 68.57 | -9.80 | 65.87 | no |
| legacy → trial | put_by_read | text | 57.06 | 53.30 | -6.63 [-9.70, -3.78] | -5.73 | -8.29 | 13 | 63.50 | -6.99 | 8.40 | no |
| develop → trial | put_by_read | text | 55.19 | 53.30 | -1.44 [-4.24, +6.57] | -1.30 | -1.59 | 11 | 45.18 | -1.45 | 14.03 | no |
| legacy → trial | put_by_read_and_update | null | 23.49 | 19.84 | -15.80 [-19.20, -11.04] | -18.10 | -13.27 | 14 | 51.87 | -15.92 | 12.42 | no |
| develop → trial | put_by_read_and_update | null | 23.16 | 19.84 | -11.59 [-15.49, -6.13] | -15.85 | -8.59 | 13 | 57.01 | -13.94 | 11.87 | no |
| legacy → trial | put_by_read_and_update | text | 55.82 | 54.30 | -2.11 [-5.36, +18.26] | -3.93 | +12.13 | 9 | 40.30 | -1.60 | 19.32 | no |
| develop → trial | put_by_read_and_update | text | 56.59 | 54.30 | +1.76 [-5.11, +20.84] | -1.72 | +3.26 | 9 | 57.19 | -2.99 | 24.66 | no |

### 106 writes series 5 (excluded)

2026-12-29T19:40:01Z to 2026-12-29T19:41:48Z, cpu3 100.00% busy, cpu7 55.75% busy

[Timings](archive/106/writes/5/samples.csv) · [Counts](archive/106/writes/5/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 16.62 | 14.58 | -13.85 [-16.10, -8.95] | -12.10 | -14.41 | 14 | 38.28 | -14.49 | 1.52 | no |
| develop → trial | put_by_read | null | 15.50 | 14.58 | -10.87 [-12.69, -3.58] | -7.81 | -11.81 | 14 | 37.41 | -10.56 | 2.01 | no |
| legacy → trial | put_by_read | text | 51.03 | 51.16 | -3.61 [-6.80, +4.76] | -0.35 | -3.91 | 11 | 31.16 | -3.63 | 0.85 | no |
| develop → trial | put_by_read | text | 50.07 | 51.16 | -0.56 [-4.46, +7.22] | +0.18 | -1.03 | 10 | 30.72 | -0.99 | 1.07 | no |
| legacy → trial | put_by_read_and_update | null | 16.41 | 17.44 | -13.88 [-15.72, -7.30] | -14.04 | -13.70 | 13 | 38.54 | -13.72 | 0.64 | no |
| develop → trial | put_by_read_and_update | null | 16.66 | 17.44 | -7.80 [-14.00, -0.63] | -7.80 | -7.53 | 13 | 39.14 | -9.44 | 0.47 | no |
| legacy → trial | put_by_read_and_update | text | 53.71 | 45.34 | -4.01 [-17.72, +0.27] | -3.36 | -10.85 | 11 | 61.38 | -3.47 | 1.98 | no |
| develop → trial | put_by_read_and_update | text | 48.06 | 45.34 | -3.83 [-8.74, -0.01] | -2.20 | -6.55 | 12 | 55.75 | -2.40 | 0.20 | no |

### 106 writes series 6 (excluded)

2026-12-29T21:24:43Z to 2026-12-29T21:26:39Z, cpu3 100.00% busy, cpu7 88.58% busy

[Timings](archive/106/writes/6/samples.csv) · [Counts](archive/106/writes/6/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 27.30 | 26.19 | -5.51 [-17.60, +21.56] | -6.53 | +3.84 | 9 | 47.33 | -11.88 | 50.55 | no |
| develop → trial | put_by_read | null | 24.56 | 26.19 | -2.27 [-13.24, +7.44] | -7.71 | +4.85 | 8 | 80.70 | -8.11 | 50.59 | no |
| legacy → trial | put_by_read | text | 66.18 | 71.12 | +1.50 [-9.65, +25.99] | +13.06 | +0.61 | 9 | 54.09 | -4.31 | 50.50 | no |
| develop → trial | put_by_read | text | 70.98 | 71.12 | +0.88 [-3.80, +4.84] | +2.79 | -4.86 | 10 | 44.62 | -0.91 | 51.25 | no |
| legacy → trial | put_by_read_and_update | null | 28.02 | 24.54 | -21.71 [-28.64, -17.62] | -21.71 | -20.47 | 14 | 67.49 | -17.73 | 50.73 | no |
| develop → trial | put_by_read_and_update | null | 32.18 | 24.54 | -18.95 [-28.77, -5.01] | -16.31 | -23.95 | 14 | 76.64 | -15.18 | 51.73 | no |
| legacy → trial | put_by_read_and_update | text | 65.25 | 64.22 | -2.98 [-14.84, +18.44] | -2.98 | -0.33 | 9 | 24.92 | -3.99 | 50.19 | no |
| develop → trial | put_by_read_and_update | text | 74.21 | 64.22 | -3.77 [-14.53, +3.66] | -0.49 | -6.99 | 10 | 38.00 | -4.07 | 51.84 | no |

### 106 writes series 7 (excluded)

2026-12-29T21:33:49Z to 2026-12-29T21:35:35Z, cpu3 100.00% busy, cpu7 20.62% busy

[Timings](archive/106/writes/7/samples.csv) · [Counts](archive/106/writes/7/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 13.47 | 11.62 | -14.42 [-25.15, -11.79] | -13.44 | -19.96 | 16 | 29.64 | -14.80 | 0.07 | no |
| develop → trial | put_by_read | null | 13.02 | 11.62 | -10.90 [-12.14, -8.98] | -10.81 | -11.53 | 13 | 28.83 | -10.88 | 0.08 | no |
| legacy → trial | put_by_read | text | 33.15 | 31.27 | -6.27 [-7.39, -4.58] | -6.29 | -6.27 | 14 | 10.69 | -6.27 | 0.04 | no |
| develop → trial | put_by_read | text | 32.00 | 31.27 | -2.05 [-5.15, -0.99] | -3.57 | -2.05 | 13 | 12.81 | -2.05 | 0.03 | no |
| legacy → trial | put_by_read_and_update | null | 13.69 | 12.03 | -12.19 [-21.21, -11.02] | -11.95 | -12.20 | 16 | 23.17 | -12.19 | 0.18 | no |
| develop → trial | put_by_read_and_update | null | 12.94 | 12.03 | -7.19 [-10.16, -5.56] | -5.57 | -11.11 | 15 | 16.06 | -7.20 | 0.15 | no |
| legacy → trial | put_by_read_and_update | text | 33.31 | 32.19 | -1.36 [-6.65, +0.83] | -0.52 | -3.46 | 10 | 33.44 | -1.36 | 0.10 | no |
| develop → trial | put_by_read_and_update | text | 32.78 | 32.19 | -0.12 [-5.66, +3.16] | +0.78 | -1.81 | 8 | 32.30 | -0.12 | 0.07 | no |

### 106 writes series 8 (excluded)

2026-12-29T21:36:45Z to 2026-12-29T21:38:28Z, cpu3 100.00% busy, cpu7 14.76% busy

[Timings](archive/106/writes/8/samples.csv) · [Counts](archive/106/writes/8/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 13.17 | 11.64 | -11.98 [-14.50, -6.69] | -11.98 | -10.49 | 15 | 21.96 | -11.97 | 0.01 | no |
| develop → trial | put_by_read | null | 13.08 | 11.64 | -10.42 [-13.21, -7.46] | -10.70 | -9.80 | 15 | 22.57 | -10.41 | 0.01 | no |
| legacy → trial | put_by_read | text | 33.10 | 31.25 | -6.13 [-7.44, -4.60] | -6.68 | -5.58 | 16 | 13.89 | -6.14 | 0.01 | no |
| develop → trial | put_by_read | text | 32.37 | 31.25 | -3.00 [-4.02, -2.18] | -3.07 | -3.00 | 15 | 13.75 | -2.93 | 0.01 | no |
| legacy → trial | put_by_read_and_update | null | 13.85 | 12.30 | -11.38 [-18.85, -9.82] | -12.11 | -10.91 | 15 | 20.49 | -11.38 | 0.01 | no |
| develop → trial | put_by_read_and_update | null | 12.98 | 12.30 | -6.35 [-9.36, -4.64] | -6.91 | -6.27 | 14 | 20.21 | -6.35 | 0.01 | no |
| legacy → trial | put_by_read_and_update | text | 32.77 | 32.16 | -2.28 [-5.98, +0.17] | -1.71 | -2.96 | 11 | 14.01 | -2.26 | 0.01 | no |
| develop → trial | put_by_read_and_update | text | 32.78 | 32.16 | -2.55 [-3.38, +0.26] | -3.18 | -1.81 | 12 | 14.27 | -2.55 | 0.01 | no |

### 106 writes series 9 (excluded)

2026-12-29T21:38:43Z to 2026-12-29T21:40:29Z, cpu3 100.00% busy, cpu7 52.96% busy

[Timings](archive/106/writes/9/samples.csv) · [Counts](archive/106/writes/9/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 14.44 | 14.92 | -13.66 [-14.56, -10.85] | -13.48 | -14.07 | 16 | 11.09 | -13.66 | 0.02 | yes |
| develop → trial | put_by_read | null | 14.43 | 14.92 | -9.90 [-11.08, -8.01] | -9.06 | -10.00 | 16 | 14.38 | -9.89 | 0.01 | no |
| legacy → trial | put_by_read | text | 55.64 | 43.51 | -5.87 [-7.32, -3.00] | -6.13 | -5.24 | 13 | 10.28 | -5.87 | 0.01 | no |
| develop → trial | put_by_read | text | 44.37 | 43.51 | -1.20 [-2.24, +0.61] | -1.51 | -1.20 | 11 | 9.36 | -1.21 | 0.01 | no |
| legacy → trial | put_by_read_and_update | null | 14.39 | 12.82 | -13.74 [-15.38, -10.17] | -14.28 | -12.81 | 15 | 17.41 | -13.73 | 0.01 | no |
| develop → trial | put_by_read_and_update | null | 13.44 | 12.82 | -8.01 [-13.86, -2.62] | -7.84 | -8.50 | 15 | 17.24 | -8.01 | 0.02 | no |
| legacy → trial | put_by_read_and_update | text | 48.71 | 49.22 | -2.99 [-4.16, -0.55] | -2.94 | -2.99 | 12 | 26.21 | -2.99 | 0.01 | no |
| develop → trial | put_by_read_and_update | text | 55.14 | 49.22 | -4.23 [-6.48, -1.43] | -4.46 | -3.82 | 12 | 26.81 | -4.23 | 0.01 | no |

### 106 writes series 10 (quiet)

2026-12-29T21:42:34Z to 2026-12-29T21:44:16Z, cpu3 100.00% busy, cpu7 4.87% busy

[Timings](archive/106/writes/10/samples.csv) · [Counts](archive/106/writes/10/counts.csv) · [Host and hashes](archive/106/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 12.92 | 10.97 | -15.11 [-16.14, -13.45] | -15.29 | -13.09 | 14 | 30.85 | -15.11 | 0.02 | no |
| develop → trial | put_by_read | null | 12.58 | 10.97 | -11.73 [-12.81, -10.65] | -12.26 | -11.04 | 14 | 33.01 | -11.73 | 0.02 | no |
| legacy → trial | put_by_read | text | 31.80 | 30.44 | -4.71 [-7.74, -4.26] | -4.71 | -4.89 | 16 | 5.81 | -4.60 | 0.03 | no |
| develop → trial | put_by_read | text | 30.97 | 30.44 | -1.81 [-2.82, -1.00] | -1.65 | -2.21 | 14 | 5.64 | -1.81 | 0.02 | no |
| legacy → trial | put_by_read_and_update | null | 13.16 | 11.70 | -11.83 [-13.80, -9.25] | -12.48 | -10.46 | 14 | 44.32 | -11.83 | 0.02 | no |
| develop → trial | put_by_read_and_update | null | 12.38 | 11.70 | -5.83 [-7.90, -4.36] | -6.96 | -5.48 | 13 | 5.82 | -5.84 | 0.01 | no |
| legacy → trial | put_by_read_and_update | text | 31.29 | 30.77 | -1.11 [-2.79, +0.67] | -0.24 | -1.77 | 10 | 6.35 | -1.10 | 0.01 | no |
| develop → trial | put_by_read_and_update | text | 31.27 | 30.77 | -2.17 [-2.75, +0.32] | -2.13 | -2.34 | 11 | 22.67 | -2.17 | 0.01 | no |

### 119 writes series 1 (excluded)

2026-12-29T18:13:53Z to 2026-12-29T18:15:44Z, cpu3 100.00% busy, cpu7 60.14% busy

[Timings](archive/119/writes/1/samples.csv) · [Counts](archive/119/writes/1/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 17.85 | 16.00 | +11.29 [-5.93, +20.16] | +5.85 | +15.97 | 11 | 51.62 | +15.00 | 16.73 | no |
| develop → trial | put_by_read | null | 15.75 | 16.00 | +8.80 [+1.51, +20.47] | +8.76 | +8.80 | 12 | 72.24 | +9.24 | 21.87 | no |
| legacy → trial | put_by_read | text | 51.46 | 56.51 | +5.21 [-5.48, +15.50] | -7.53 | +12.33 | 9 | 65.54 | +7.74 | 20.49 | no |
| develop → trial | put_by_read | text | 43.79 | 56.51 | +23.77 [-7.96, +33.77] | +9.82 | +30.71 | 11 | 78.73 | +23.11 | 12.37 | no |
| legacy → trial | put_by_read_and_update | null | 14.62 | 19.37 | +9.36 [+4.14, +27.74] | +22.06 | +6.29 | 12 | 58.09 | +9.36 | 7.86 | no |
| develop → trial | put_by_read_and_update | null | 16.03 | 19.37 | +6.81 [+2.99, +23.64] | +12.96 | +4.70 | 13 | 58.06 | +9.54 | 9.60 | no |
| legacy → trial | put_by_read_and_update | text | 50.55 | 52.89 | +3.33 [-5.25, +16.31] | +6.91 | -1.42 | 8 | 43.02 | -1.34 | 7.96 | no |
| develop → trial | put_by_read_and_update | text | 52.72 | 52.89 | +4.71 [-2.10, +14.04] | -4.21 | +9.89 | 12 | 61.37 | +6.23 | 8.24 | no |

### 119 writes series 2 (excluded)

2026-12-29T18:31:04Z to 2026-12-29T18:32:53Z, cpu3 100.00% busy, cpu7 48.30% busy

[Timings](archive/119/writes/2/samples.csv) · [Counts](archive/119/writes/2/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 11.80 | 15.11 | +20.00 [+16.02, +25.65] | +22.02 | +18.45 | 15 | 46.14 | +19.59 | 16.42 | no |
| develop → trial | put_by_read | null | 13.17 | 15.11 | +13.77 [+8.85, +18.42] | +11.45 | +14.45 | 14 | 39.74 | +11.79 | 17.22 | no |
| legacy → trial | put_by_read | text | 37.19 | 35.01 | +3.56 [-3.04, +10.06] | +5.96 | +1.50 | 10 | 37.22 | +2.23 | 41.46 | no |
| develop → trial | put_by_read | text | 37.68 | 35.01 | -1.01 [-7.27, +5.65] | -1.80 | +1.76 | 9 | 45.13 | -0.55 | 43.12 | no |
| legacy → trial | put_by_read_and_update | null | 16.21 | 17.42 | +2.97 [+0.74, +9.39] | +4.17 | +2.97 | 12 | 45.35 | +2.98 | 31.74 | no |
| develop → trial | put_by_read_and_update | null | 17.66 | 17.42 | +2.83 [-4.35, +19.74] | +5.09 | -1.39 | 10 | 34.93 | +3.27 | 27.63 | no |
| legacy → trial | put_by_read_and_update | text | 35.73 | 36.42 | +1.08 [-6.81, +3.21] | -3.18 | +2.45 | 9 | 43.37 | +1.15 | 41.92 | no |
| develop → trial | put_by_read_and_update | text | 34.32 | 36.42 | +4.02 [-0.81, +12.94] | +1.04 | +6.12 | 12 | 43.89 | +2.70 | 34.94 | no |

### 119 writes series 3 (excluded)

2026-12-29T18:34:14Z to 2026-12-29T18:36:02Z, cpu3 100.00% busy, cpu7 60.07% busy

[Timings](archive/119/writes/3/samples.csv) · [Counts](archive/119/writes/3/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 17.51 | 21.26 | +22.57 [+16.58, +29.98] | +21.43 | +23.71 | 14 | 58.85 | +25.01 | 21.80 | no |
| develop → trial | put_by_read | null | 17.32 | 21.26 | +10.18 [+4.29, +25.91] | +14.35 | +7.07 | 14 | 57.28 | +12.36 | 22.83 | no |
| legacy → trial | put_by_read | text | 48.90 | 53.30 | +6.91 [-2.94, +10.97] | +0.43 | +8.10 | 11 | 47.67 | +8.10 | 17.26 | no |
| develop → trial | put_by_read | text | 48.48 | 53.30 | +0.92 [-1.71, +5.63] | +0.84 | +0.92 | 9 | 14.36 | +1.02 | 13.04 | no |
| legacy → trial | put_by_read_and_update | null | 20.69 | 21.60 | +2.68 [-2.07, +8.49] | +2.68 | +2.61 | 10 | 56.36 | +5.68 | 23.81 | no |
| develop → trial | put_by_read_and_update | null | 19.38 | 21.60 | +9.62 [-15.82, +15.24] | +12.11 | +7.66 | 11 | 45.35 | +10.78 | 18.99 | no |
| legacy → trial | put_by_read_and_update | text | 53.35 | 51.00 | +1.18 [-4.37, +5.16] | -2.24 | +1.95 | 9 | 27.59 | +1.70 | 8.07 | no |
| develop → trial | put_by_read_and_update | text | 47.77 | 51.00 | +1.39 [-1.42, +9.15] | -1.08 | +1.80 | 11 | 26.26 | +1.80 | 11.79 | no |

### 119 writes series 4 (excluded)

2026-12-29T18:36:07Z to 2026-12-29T18:37:54Z, cpu3 100.00% busy, cpu7 31.41% busy

[Timings](archive/119/writes/4/samples.csv) · [Counts](archive/119/writes/4/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 10.90 | 13.10 | +19.72 [+16.76, +23.52] | +17.47 | +22.76 | 14 | 65.77 | +19.11 | 3.31 | no |
| develop → trial | put_by_read | null | 11.91 | 13.10 | +9.97 [-1.35, +14.37] | +1.69 | +10.22 | 12 | 66.48 | +11.16 | 5.91 | no |
| legacy → trial | put_by_read | text | 30.90 | 32.01 | +5.11 [+1.51, +29.75] | +19.06 | +3.06 | 13 | 60.14 | +5.13 | 0.57 | no |
| develop → trial | put_by_read | text | 31.19 | 32.01 | +2.62 [+1.73, +8.76] | +4.90 | +2.62 | 15 | 38.43 | +2.61 | 0.47 | no |
| legacy → trial | put_by_read_and_update | null | 12.66 | 13.14 | +3.10 [+1.33, +6.14] | +3.97 | +1.76 | 13 | 46.82 | +3.35 | 0.49 | no |
| develop → trial | put_by_read_and_update | null | 12.51 | 13.14 | +5.39 [+4.38, +12.53] | +5.86 | +5.38 | 15 | 45.49 | +6.00 | 1.23 | no |
| legacy → trial | put_by_read_and_update | text | 31.98 | 32.59 | +3.09 [+2.14, +7.50] | +3.46 | +2.65 | 13 | 23.32 | +2.66 | 0.48 | no |
| develop → trial | put_by_read_and_update | text | 31.80 | 32.59 | +4.12 [+1.82, +7.71] | +4.95 | +2.72 | 13 | 38.20 | +2.90 | 0.27 | no |

### 119 writes series 5 (excluded)

2026-12-29T18:38:09Z to 2026-12-29T18:40:01Z, cpu3 100.00% busy, cpu7 64.68% busy

[Timings](archive/119/writes/5/samples.csv) · [Counts](archive/119/writes/5/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 18.66 | 23.67 | +16.41 [+0.88, +25.64] | +14.53 | +16.41 | 12 | 45.80 | +18.46 | 36.54 | no |
| develop → trial | put_by_read | null | 21.26 | 23.67 | +11.74 [+0.75, +18.88] | +11.74 | +11.85 | 12 | 59.26 | +8.48 | 32.77 | no |
| legacy → trial | put_by_read | text | 50.73 | 61.92 | +2.58 [+0.54, +32.19] | +15.75 | +1.42 | 12 | 58.98 | +5.99 | 40.15 | no |
| develop → trial | put_by_read | text | 56.00 | 61.92 | +4.57 [-0.80, +27.87] | +9.40 | +3.28 | 9 | 25.60 | +0.94 | 29.25 | no |
| legacy → trial | put_by_read_and_update | null | 20.20 | 23.40 | +3.80 [-3.38, +9.31] | +6.03 | -0.55 | 10 | 29.79 | +3.35 | 40.06 | no |
| develop → trial | put_by_read_and_update | null | 19.74 | 23.40 | +7.08 [+1.37, +28.63] | +8.14 | +6.15 | 12 | 45.38 | +9.60 | 36.69 | no |
| legacy → trial | put_by_read_and_update | text | 58.00 | 59.50 | -0.07 [-9.27, +1.87] | +1.97 | -7.10 | 8 | 57.42 | +1.32 | 44.16 | no |
| develop → trial | put_by_read_and_update | text | 55.43 | 59.50 | +1.74 [-3.86, +12.83] | +6.28 | -3.58 | 10 | 38.97 | +0.87 | 39.22 | no |

### 119 writes series 6 (quiet)

2026-12-29T19:08:50Z to 2026-12-29T19:10:32Z, cpu3 100.00% busy, cpu7 2.41% busy

[Timings](archive/119/writes/6/samples.csv) · [Counts](archive/119/writes/6/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 10.65 | 12.73 | +19.36 [+18.46, +21.37] | +19.47 | +19.04 | 15 | 4.79 | +19.36 | 0.01 | yes |
| develop → trial | put_by_read | null | 11.40 | 12.73 | +11.19 [+10.20, +13.55] | +11.19 | +11.49 | 16 | 5.07 | +11.19 | 0.01 | yes |
| legacy → trial | put_by_read | text | 29.68 | 30.80 | +3.73 [+2.79, +4.41] | +2.73 | +4.09 | 16 | 6.93 | +3.73 | 0.04 | no |
| develop → trial | put_by_read | text | 30.25 | 30.80 | +2.42 [+0.46, +3.53] | +2.12 | +2.72 | 14 | 5.25 | +2.41 | 0.03 | no |
| legacy → trial | put_by_read_and_update | null | 12.53 | 12.87 | +3.20 [+1.75, +8.64] | +2.50 | +6.77 | 14 | 7.31 | +3.19 | 0.02 | no |
| develop → trial | put_by_read_and_update | null | 12.08 | 12.87 | +7.94 [+5.35, +11.06] | +6.99 | +8.91 | 16 | 7.75 | +7.94 | 0.02 | yes |
| legacy → trial | put_by_read_and_update | text | 31.05 | 31.66 | +2.13 [+0.80, +2.55] | +1.86 | +2.36 | 13 | 10.83 | +2.14 | 0.01 | no |
| develop → trial | put_by_read_and_update | text | 30.66 | 31.66 | +2.46 [+0.63, +3.12] | +2.73 | +1.05 | 14 | 9.29 | +2.46 | 0.01 | no |

### 119 writes series 7 (quiet)

2026-12-29T21:46:07Z to 2026-12-29T21:47:48Z, cpu3 99.99% busy, cpu7 3.50% busy

[Timings](archive/119/writes/7/samples.csv) · [Counts](archive/119/writes/7/counts.csv) · [Host and hashes](archive/119/writes/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | put_by_read | null | 10.81 | 12.95 | +19.82 [+16.64, +20.22] | +20.01 | +19.32 | 16 | 10.03 | +19.83 | 0.01 | yes |
| develop → trial | put_by_read | null | 11.60 | 12.95 | +11.51 [+8.99, +13.15] | +12.22 | +9.04 | 15 | 7.51 | +11.53 | 0.01 | yes |
| legacy → trial | put_by_read | text | 29.99 | 30.90 | +3.35 [+2.35, +4.06] | +2.73 | +3.53 | 14 | 10.43 | +3.45 | 0.02 | no |
| develop → trial | put_by_read | text | 30.34 | 30.90 | +1.88 [+1.02, +4.47] | +1.69 | +1.91 | 14 | 7.48 | +1.88 | 0.01 | no |
| legacy → trial | put_by_read_and_update | null | 12.70 | 12.92 | +1.87 [-0.32, +3.52] | +2.63 | +0.07 | 11 | 17.80 | +1.87 | 0.04 | no |
| develop → trial | put_by_read_and_update | null | 12.30 | 12.92 | +5.54 [+2.47, +7.61] | +3.79 | +6.67 | 13 | 19.11 | +5.54 | 0.03 | no |
| legacy → trial | put_by_read_and_update | text | 31.20 | 31.59 | +1.73 [-0.33, +2.31] | +1.22 | +2.63 | 11 | 24.59 | +1.73 | 0.01 | no |
| develop → trial | put_by_read_and_update | text | 31.17 | 31.59 | +2.01 [+0.40, +2.58] | +2.18 | +1.53 | 12 | 21.71 | +2.01 | 0.01 | no |

### 106 slots series 1 (quiet)

2026-12-29T21:48:18Z to 2026-12-29T21:50:19Z, cpu3 100.00% busy, cpu7 5.17% busy

[Timings](archive/106/slots/1/samples.csv) · [Counts](archive/106/slots/1/counts.csv) · [Host and hashes](archive/106/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 4.43 | 3.79 | -14.94 [-16.03, -14.20] | -15.20 | -14.67 | 16 | 10.62 | -14.94 | 0.02 | yes |
| develop → trial | get_into_init | null | 4.41 | 3.79 | -14.56 [-18.96, -13.85] | -16.86 | -14.40 | 16 | 11.08 | -14.55 | 0.01 | yes |
| legacy → trial | get_into_init | text | 22.71 | 23.12 | +2.76 [+1.16, +3.89] | +1.73 | +3.34 | 13 | 10.95 | +2.77 | 0.02 | no |
| develop → trial | get_into_init | text | 21.80 | 23.12 | +5.98 [+2.71, +6.71] | +6.19 | +5.72 | 14 | 10.95 | +5.99 | 0.01 | no |
| legacy → trial | get_into_uninit | null | 3.97 | 3.58 | -9.72 [-12.09, -6.52] | -9.72 | -9.23 | 13 | 12.27 | -9.70 | 0.03 | no |
| develop → trial | get_into_uninit | null | 4.11 | 3.58 | -12.62 [-14.30, -9.15] | -13.29 | -12.28 | 14 | 25.93 | -12.93 | 0.02 | no |
| legacy → trial | get_into_uninit | text | 22.99 | 22.67 | -2.18 [-4.92, -1.16] | -1.95 | -3.57 | 13 | 9.38 | -2.17 | 0.03 | no |
| develop → trial | get_into_uninit | text | 23.00 | 22.67 | -0.99 [-3.33, +0.14] | -0.99 | -1.86 | 12 | 14.91 | -1.00 | 0.03 | no |

### 106 slots series 2 (excluded)

2026-12-30T10:08:04Z to 2026-12-30T10:10:04Z, cpu3 100.00% busy, cpu7 25.49% busy

[Timings](archive/106/slots/2/samples.csv) · [Counts](archive/106/slots/2/counts.csv) · [Host and hashes](archive/106/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 5.11 | 4.50 | -16.32 [-24.14, -11.73] | -19.09 | -15.40 | 15 | 40.07 | -16.32 | 0.01 | no |
| develop → trial | get_into_init | null | 5.29 | 4.50 | -12.76 [-19.89, -7.03] | -8.65 | -16.48 | 13 | 36.12 | -12.75 | 0.02 | no |
| legacy → trial | get_into_init | text | 24.60 | 24.51 | +0.74 [-10.17, +3.26] | +1.33 | -2.74 | 9 | 35.86 | +0.72 | 0.02 | no |
| develop → trial | get_into_init | text | 25.19 | 24.51 | -3.74 [-8.46, +5.87] | -1.69 | -3.74 | 9 | 55.04 | -3.89 | 0.01 | no |
| legacy → trial | get_into_uninit | null | 4.33 | 3.91 | -8.33 [-13.26, -3.58] | -12.16 | -5.19 | 14 | 28.73 | -8.32 | 0.02 | no |
| develop → trial | get_into_uninit | null | 4.61 | 3.91 | -13.07 [-16.78, -1.73] | -15.84 | -5.56 | 13 | 28.73 | -13.07 | 0.03 | no |
| legacy → trial | get_into_uninit | text | 25.43 | 23.67 | -2.90 [-4.77, +1.59] | -3.09 | -1.32 | 10 | 37.06 | -2.90 | 0.02 | no |
| develop → trial | get_into_uninit | text | 26.26 | 23.67 | -2.06 [-6.45, +2.42] | -2.64 | -2.06 | 10 | 41.44 | -2.07 | 0.02 | no |

### 106 slots series 3 (quiet)

2026-12-30T10:10:24Z to 2026-12-30T10:12:27Z, cpu3 100.00% busy, cpu7 5.50% busy

[Timings](archive/106/slots/3/samples.csv) · [Counts](archive/106/slots/3/counts.csv) · [Host and hashes](archive/106/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 4.40 | 3.71 | -15.64 [-16.35, -15.15] | -15.46 | -15.93 | 15 | 15.72 | -15.65 | 0.01 | no |
| develop → trial | get_into_init | null | 4.34 | 3.71 | -15.42 [-18.88, -13.89] | -14.07 | -16.39 | 15 | 17.73 | -15.41 | 0.02 | no |
| legacy → trial | get_into_init | text | 22.04 | 22.74 | +3.35 [+0.99, +4.45] | +2.32 | +4.17 | 12 | 9.76 | +3.33 | 0.03 | no |
| develop → trial | get_into_init | text | 21.44 | 22.74 | +3.70 [-0.28, +6.81] | +6.17 | +2.23 | 12 | 12.40 | +3.70 | 0.02 | no |
| legacy → trial | get_into_uninit | null | 3.95 | 3.54 | -9.93 [-13.78, -4.12] | -6.72 | -11.22 | 14 | 19.99 | -9.91 | 0.02 | no |
| develop → trial | get_into_uninit | null | 4.03 | 3.54 | -9.64 [-13.64, -5.80] | -9.49 | -11.04 | 15 | 17.07 | -9.64 | 0.01 | no |
| legacy → trial | get_into_uninit | text | 22.47 | 22.11 | +0.42 [-2.85, +3.64] | -1.42 | +1.77 | 8 | 11.40 | +0.43 | 0.03 | no |
| develop → trial | get_into_uninit | text | 22.44 | 22.11 | +1.14 [-1.25, +2.02] | +0.27 | +1.64 | 9 | 7.76 | +1.13 | 0.03 | no |

### 119 slots series 1 (excluded)

2026-12-30T09:39:37Z to 2026-12-30T09:41:34Z, cpu3 100.00% busy, cpu7 28.08% busy

[Timings](archive/119/slots/1/samples.csv) · [Counts](archive/119/slots/1/counts.csv) · [Host and hashes](archive/119/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 4.21 | 4.12 | -3.34 [-7.86, +3.62] | -3.76 | +0.01 | 10 | 21.80 | -2.05 | 0.06 | no |
| develop → trial | get_into_init | null | 5.12 | 4.12 | -15.24 [-20.95, -13.41] | -15.24 | -16.66 | 15 | 28.67 | -14.53 | 0.03 | no |
| legacy → trial | get_into_init | text | 24.43 | 24.99 | +1.46 [-0.76, +5.59] | +2.35 | +0.63 | 11 | 47.79 | +1.48 | 0.02 | no |
| develop → trial | get_into_init | text | 25.56 | 24.99 | -0.74 [-6.37, +1.05] | +0.78 | -4.87 | 9 | 31.01 | -0.74 | 0.04 | no |
| legacy → trial | get_into_uninit | null | 4.24 | 4.01 | -0.88 [-11.49, +8.73] | -6.21 | +3.67 | 9 | 45.28 | -0.88 | 0.03 | no |
| develop → trial | get_into_uninit | null | 4.72 | 4.01 | -10.09 [-18.73, -4.52] | -10.87 | -10.09 | 13 | 40.48 | -8.64 | 0.05 | no |
| legacy → trial | get_into_uninit | text | 24.56 | 25.08 | +3.45 [-1.29, +12.69] | +3.23 | +7.03 | 11 | 32.22 | +3.45 | 0.02 | no |
| develop → trial | get_into_uninit | text | 24.32 | 25.08 | -3.19 [-4.66, +5.62] | -4.48 | +0.18 | 11 | 43.39 | -3.19 | 0.02 | no |

### 119 slots series 2 (excluded)

2026-12-30T09:56:55Z to 2026-12-30T09:58:52Z, cpu3 100.00% busy, cpu7 24.70% busy

[Timings](archive/119/slots/2/samples.csv) · [Counts](archive/119/slots/2/counts.csv) · [Host and hashes](archive/119/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 4.62 | 4.53 | -3.76 [-6.24, -1.27] | -3.76 | -3.79 | 13 | 30.47 | -3.65 | 0.09 | no |
| develop → trial | get_into_init | null | 4.86 | 4.53 | -9.88 [-15.77, -6.26] | -13.47 | -8.29 | 14 | 27.88 | -9.86 | 0.05 | no |
| legacy → trial | get_into_init | text | 22.83 | 23.05 | +2.61 [+0.52, +6.08] | +2.83 | +2.61 | 12 | 19.55 | +2.62 | 0.02 | no |
| develop → trial | get_into_init | text | 23.12 | 23.05 | +0.67 [-2.69, +5.27] | +0.67 | +1.23 | 11 | 26.65 | +0.67 | 0.02 | no |
| legacy → trial | get_into_uninit | null | 3.90 | 3.64 | -8.97 [-20.80, -4.96] | -8.97 | -9.13 | 15 | 37.62 | -8.99 | 0.03 | no |
| develop → trial | get_into_uninit | null | 4.26 | 3.64 | -14.44 [-16.19, -11.47] | -14.44 | -13.46 | 15 | 29.47 | -14.07 | 0.05 | no |
| legacy → trial | get_into_uninit | text | 23.90 | 23.26 | -5.38 [-9.70, +1.21] | -5.38 | -5.13 | 11 | 35.67 | -5.38 | 0.02 | no |
| develop → trial | get_into_uninit | text | 24.67 | 23.26 | -4.45 [-7.93, +1.49] | -5.16 | -2.45 | 11 | 30.32 | -4.43 | 0.02 | no |

### 119 slots series 3 (quiet)

2026-12-30T10:04:47Z to 2026-12-30T10:06:49Z, cpu3 100.00% busy, cpu7 2.69% busy

[Timings](archive/119/slots/3/samples.csv) · [Counts](archive/119/slots/3/counts.csv) · [Host and hashes](archive/119/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 3.87 | 3.74 | -3.40 [-5.77, +2.77] | -4.73 | -0.20 | 11 | 16.12 | -3.41 | 0.01 | no |
| develop → trial | get_into_init | null | 4.33 | 3.74 | -13.67 [-14.48, -8.22] | -14.17 | -12.81 | 15 | 13.23 | -13.67 | 0.01 | yes |
| legacy → trial | get_into_init | text | 21.90 | 22.33 | +1.68 [-2.45, +2.35] | +1.55 | +1.68 | 11 | 35.41 | +1.68 | 0.02 | no |
| develop → trial | get_into_init | text | 22.34 | 22.33 | +0.53 [-0.51, +1.05] | +0.33 | +0.82 | 10 | 6.19 | +0.52 | 0.02 | no |
| legacy → trial | get_into_uninit | null | 3.76 | 3.48 | -7.76 [-8.91, -6.05] | -6.94 | -8.06 | 15 | 13.27 | -7.76 | 0.02 | no |
| develop → trial | get_into_uninit | null | 4.02 | 3.48 | -13.26 [-13.45, -13.12] | -13.22 | -13.39 | 16 | 7.02 | -13.25 | 0.01 | yes |
| legacy → trial | get_into_uninit | text | 22.31 | 22.19 | -1.47 [-3.42, -0.87] | -1.61 | -1.41 | 13 | 9.48 | -1.47 | 0.02 | no |
| develop → trial | get_into_uninit | text | 22.71 | 22.19 | -2.34 [-3.68, -1.63] | -2.04 | -2.40 | 14 | 8.63 | -2.33 | 0.02 | no |

### 119 slots series 4 (quiet)

2026-12-30T10:13:02Z to 2026-12-30T10:15:03Z, cpu3 99.99% busy, cpu7 2.82% busy

[Timings](archive/119/slots/4/samples.csv) · [Counts](archive/119/slots/4/counts.csv) · [Host and hashes](archive/119/slots/provenance.json)

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → trial | get_into_init | null | 3.86 | 3.71 | -3.80 [-4.86, -2.95] | -4.07 | -3.53 | 14 | 11.95 | -3.80 | 0.02 | no |
| develop → trial | get_into_init | null | 4.32 | 3.71 | -14.33 [-14.89, -12.13] | -14.33 | -14.17 | 16 | 9.54 | -14.33 | 0.02 | yes |
| legacy → trial | get_into_init | text | 22.01 | 22.42 | +1.99 [-0.53, +2.59] | +2.19 | +0.30 | 10 | 4.77 | +2.00 | 0.02 | no |
| develop → trial | get_into_init | text | 22.32 | 22.42 | +0.75 [-0.24, +1.53] | +0.83 | +0.69 | 11 | 4.21 | +0.76 | 0.03 | no |
| legacy → trial | get_into_uninit | null | 3.76 | 3.48 | -6.94 [-7.38, -5.86] | -7.01 | -6.94 | 15 | 6.96 | -6.95 | 0.02 | no |
| develop → trial | get_into_uninit | null | 4.03 | 3.48 | -13.54 [-14.24, -12.54] | -13.60 | -13.18 | 15 | 16.17 | -13.60 | 0.04 | no |
| legacy → trial | get_into_uninit | text | 22.29 | 22.13 | -0.32 [-1.33, +0.23] | -0.32 | -0.39 | 10 | 11.41 | -0.31 | 0.01 | no |
| develop → trial | get_into_uninit | text | 22.63 | 22.13 | -1.98 [-2.42, -0.74] | -1.32 | -2.15 | 13 | 3.96 | -1.97 | 0.02 | no |

## Both quiet series

| Bytes | Operation | Label | Baseline | First | Second | Result |
|---:|---|---|---|---|---|---|
| 106 | get_vec | null | legacy | gain | gain | gain |
| 106 | get_vec | null | develop | gain | gain | gain |
| 106 | get_vec | text | legacy | inconclusive | inconclusive | inconclusive |
| 106 | get_vec | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | get_vec | null | legacy | gain | gain | gain |
| 119 | get_vec | null | develop | inconclusive | inconclusive | inconclusive |
| 119 | get_vec | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | get_vec | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read | null | legacy | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read | text | legacy | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read_and_update | null | legacy | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read_and_update | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read_and_update | text | legacy | inconclusive | inconclusive | inconclusive |
| 106 | put_by_read_and_update | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | put_by_read | null | legacy | loss | loss | loss |
| 119 | put_by_read | null | develop | loss | loss | loss |
| 119 | put_by_read | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | put_by_read | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | put_by_read_and_update | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | put_by_read_and_update | null | develop | loss | inconclusive | inconclusive |
| 119 | put_by_read_and_update | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | put_by_read_and_update | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | get_into_init | null | legacy | gain | inconclusive | inconclusive |
| 106 | get_into_init | null | develop | gain | inconclusive | inconclusive |
| 106 | get_into_init | text | legacy | inconclusive | inconclusive | inconclusive |
| 106 | get_into_init | text | develop | inconclusive | inconclusive | inconclusive |
| 106 | get_into_uninit | null | legacy | inconclusive | inconclusive | inconclusive |
| 106 | get_into_uninit | null | develop | inconclusive | inconclusive | inconclusive |
| 106 | get_into_uninit | text | legacy | inconclusive | inconclusive | inconclusive |
| 106 | get_into_uninit | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | get_into_init | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | get_into_init | null | develop | gain | gain | gain |
| 119 | get_into_init | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | get_into_init | text | develop | inconclusive | inconclusive | inconclusive |
| 119 | get_into_uninit | null | legacy | inconclusive | inconclusive | inconclusive |
| 119 | get_into_uninit | null | develop | gain | inconclusive | inconclusive |
| 119 | get_into_uninit | text | legacy | inconclusive | inconclusive | inconclusive |
| 119 | get_into_uninit | text | develop | inconclusive | inconclusive | inconclusive |

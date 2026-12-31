# Paired 16-row weighted subscriber calls

Positive means slower for the second subscriber. Clears applies to one series.

**Attempts only.** No two-series decisions are reported.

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

1 of 2 required quiet series recorded.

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

1 of 2 required quiet series recorded.

## 119 source bytes

| Subscriber | Batch (mod 64) | Bytes | C entry (mod 64) | Rust dispatch (mod 64) |
|---|---:|---:|---:|---:|
| legacy-original | 0x1d30 (48) | 105 | 0x13940 (0) | 0x15070 (48) |
| legacy-trial | 0x1d30 (48) | 260 | 0x13940 (0) | 0x15070 (48) |
| develop-original | 0x1d40 (0) | 105 | 0x73b30 (48) | 0x8b670 (48) |
| develop-trial | 0x1d40 (0) | 260 | 0x73b30 (48) | 0x8b670 (48) |

legacy loaded SHA-256 `993a81e4401c12f948894336668820c139f2e511bfca73956fe6769643a8b131`

develop loaded SHA-256 `3265a58a278519385184888b475ed5fe1a99758c71e01f9a9e3bb1ed074c5dc1`

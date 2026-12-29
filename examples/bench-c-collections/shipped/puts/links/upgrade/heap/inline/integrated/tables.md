# Paired 16-row writes on integrated develop

Positive means slower on develop. Clears applies to one series.

## 106 source bytes

| Build | Heap call | Control call | C entry | Rust writer | Writer mod 64 | Changed instruction offsets |
|---|---|---|---|---|---:|---|
| legacy | 0x157d | 0x24d3 | 0x14550 | 0x14b10 | 16 | +08f |
| develop | 0x154d | 0x2231 | 0x74770 | 0x8a730 | 48 | +0d2 |

Loaded legacy SHA-256 `142f087e7623b27853a8cb860c820c9d5caf4c80a8db615ed517a34e200322d4`

Loaded develop SHA-256 `1c3508ba54cbdaddbf655d4f24d72f2acbc7b3cad241768f8e4084a59eccfa52`

### 106 heap series 1 (quiet)

2026-12-29T12:06:24Z to 2026-12-29T12:07:00Z, cpu3 100.00% busy, cpu7 6.18% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.10 | 52.70 | +5.39 [+3.71, +6.38] | +4.99 | +5.74 | 15 | 5.23 | +5.39 | 0.00 | yes |
| legacy → develop | put_slice | text | 754.35 | 760.37 | +0.32 [-0.88, +3.08] | +0.09 | +0.51 | 10 | 6.53 | +0.33 | 0.00 | no |

### 106 heap series 2 (quiet)

2026-12-29T12:09:21Z to 2026-12-29T12:10:00Z, cpu3 100.00% busy, cpu7 4.05% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.21 | 51.95 | +5.42 [+4.98, +6.44] | +5.74 | +5.20 | 16 | 2.73 | +5.41 | 0.02 | yes |
| legacy → develop | put_slice | text | 727.69 | 733.13 | +0.84 [-0.08, +1.92] | +0.75 | +1.03 | 12 | 5.97 | +0.86 | 0.03 | no |

### 106 control series 1 (quiet)

2026-12-29T12:07:05Z to 2026-12-29T12:07:41Z, cpu3 100.00% busy, cpu7 2.91% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 49.20 | 52.73 | +6.54 [+6.18, +7.48] | +6.85 | +6.45 | 16 | 3.83 | +6.54 | 0.00 | yes |
| legacy → develop | put_slice | text | 734.23 | 743.62 | +2.27 [+0.48, +4.70] | +3.77 | +1.66 | 14 | 8.95 | +2.27 | 0.00 | no |

### 106 control series 2 (quiet)

2026-12-29T12:10:10Z to 2026-12-29T12:10:47Z, cpu3 100.00% busy, cpu7 4.42% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 48.42 | 51.72 | +6.57 [+5.47, +7.50] | +6.73 | +6.57 | 15 | 4.81 | +6.58 | 0.01 | yes |
| legacy → develop | put_slice | text | 722.85 | 723.97 | +1.14 [-1.17, +1.67] | +0.69 | +1.20 | 10 | 5.75 | +1.14 | 0.01 | no |

## 119 source bytes

| Build | Heap call | Control call | C entry | Rust writer | Writer mod 64 | Changed instruction offsets |
|---|---|---|---|---|---:|---|
| legacy | 0x157d | 0x24d3 | 0x14560 | 0x14b20 | 32 | none |
| develop | 0x154d | 0x2231 | 0x747c0 | 0x8a780 | 0 | +0d2 |

Loaded legacy SHA-256 `50664c44ef2d1daa0f7e3397ed80646466cc524c8e03ce481fe716cd1d2c06f7`

Loaded develop SHA-256 `a197920d670bf60df10025cdcb3e17dec0d7312e50cfa17198f82f1fe4d8e7db`

### 119 heap series 1 (quiet)

2026-12-29T12:07:46Z to 2026-12-29T12:08:29Z, cpu3 100.00% busy, cpu7 3.89% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.88 | 42.25 | -17.19 [-17.88, -15.14] | -17.51 | -16.06 | 15 | 5.78 | -17.19 | 0.01 | yes |
| legacy → develop | put_slice | text | 744.45 | 737.93 | -0.66 [-1.67, +0.04] | -0.33 | -1.30 | 12 | 4.12 | -0.66 | 0.01 | no |

### 119 heap series 2 (quiet)

2026-12-29T12:10:52Z to 2026-12-29T12:11:34Z, cpu3 100.00% busy, cpu7 2.14% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 50.87 | 42.25 | -17.22 [-18.13, -15.42] | -17.60 | -17.00 | 16 | 5.97 | -17.24 | 0.02 | yes |
| legacy → develop | put_slice | text | 740.01 | 736.14 | -1.44 [-2.15, -0.16] | -0.49 | -2.29 | 13 | 9.72 | -1.45 | 0.02 | no |

### 119 control series 1 (quiet)

2026-12-29T12:08:34Z to 2026-12-29T12:09:16Z, cpu3 100.00% busy, cpu7 3.08% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.52 | 41.88 | -18.16 [-19.25, -17.71] | -17.72 | -19.05 | 16 | 2.84 | -18.16 | 0.01 | yes |
| legacy → develop | put_slice | text | 736.70 | 725.64 | -1.66 [-2.78, -1.18] | -1.82 | -1.63 | 15 | 7.19 | -1.66 | 0.02 | no |

### 119 control series 2 (quiet)

2026-12-29T12:11:39Z to 2026-12-29T12:12:21Z, cpu3 100.00% busy, cpu7 2.34% busy

| A → B | Operation | Label | A ns | B ns | Wall % [Q1, Q3] | ABBA % | BAAB % | Agree | Repeat p90 % | CPU % | Off CPU p90 % | Clears |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| legacy → develop | put_slice | null | 51.05 | 41.81 | -18.26 [-18.84, -17.01] | -18.53 | -17.93 | 16 | 8.02 | -18.26 | 0.01 | yes |
| legacy → develop | put_slice | text | 733.33 | 723.66 | -1.37 [-2.90, -0.67] | -1.99 | -1.21 | 14 | 7.04 | -1.22 | 0.02 | no |

## Both quiet series

| Source bytes | Caller | Label | First | Second | Result |
|---:|---|---|---|---|---|
| 106 | heap | null | loss | loss | loss |
| 106 | heap | text | inconclusive | inconclusive | inconclusive |
| 106 | control | null | loss | loss | loss |
| 106 | control | text | inconclusive | inconclusive | inconclusive |
| 119 | heap | null | gain | gain | gain |
| 119 | heap | text | inconclusive | inconclusive | inconclusive |
| 119 | control | null | gain | gain | gain |
| 119 | control | text | inconclusive | inconclusive | inconclusive |

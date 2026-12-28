# Owned C reads with the original and migrated cleanup

C callers upgrading from 0.5.1 need the cost of reading **and releasing**
an owned result. The [earlier measurements](../README.md#what-changed)
skip individual drops on null labels. For ID 55 the original caller runs
`storage_get(s, &p)`, adds 55 on success and calls `payload_drop(&p)`
even for null. The migrated caller uses `labelled_storage_get(s, &p)`
and `labelled_drop_payload(&p)` on the same path.

For IDs 0 through 15, replace `storage_get_vec(s, &rows, &len)`, 16
`payload_drop(&rows[j])` calls and `perftest_free(rows)` with
`labelled_storage_get_vec(s, &batch)`, `labelled_batch_view(&batch)`
and one `labelled_drop_batch(&batch)`. Both loops add 120 before
releasing the last owner. See the [complete calls and checks](method.md).

**All four full loops took less time on develop in every round.**
No comparison showed a repeatable loss. The size of the gain depends
on how the caller releases results.

- **Null single.** With the drop, time fell 43.83% and 43.17%. The
  conditional controls saved 60.48% and 60.60%, close to the earlier
  57–61%. For example, in series 1 the full loop took 8.24 ns on
  0.5.1 and 4.63 ns on develop. Skipping the drop gave 7.63 and 3.02 ns.
- **Null batch.** Switching from 16 drops and a free to one batch drop
  saved 38.60% and 38.36%. The controls saved 29.08% and 28.94%.
  The earlier 26–27% also came from a legacy loop that skipped all
  16 null drops. The modern batch cleanup stays the same throughout.
- **Text.** Full singles saved 9.62% and 10.03%. Full batches saved
  5.03% and 5.29%, narrowly clearing repeat noise of 4.80% and 4.90%.
  The conditional single also improved. The **conditional text batch
  remains unresolved**. It cleared the rule once, then its 4.06% gain
  fell below 4.85% noise despite all 16 rounds favoring develop.

The pairs compare releases under each policy. Differences between
policies are descriptive. The [linked instructions](method.md#linked-instructions)
show different branches and library offsets as well as different
cleanup. No timing here estimates a cost per drop. These ordinary
getters also differ from the [live and vacant slot operations](../slots/cleanup/README.md).

## Paired timings

A is [0.5.1](https://github.com/milyin/prebindgen/tree/5e149f869710dfb71162c5af854c20e3ccb44cef)
and B is [integrated develop](https://github.com/milyin/prebindgen/tree/ef6ea22c59e0110ae8ff824f2a2c806daa68b2cd).
Full uses the calls above. Control skips individual drops for null labels.
Both policies use the same modern batch function. Text means
`"hello, payload"` on every row.

A and B are median wall ns per call over 32 launches each. Change, inclusive
quartiles, order splits and thread CPU are paired percentages. Negative
means B took less time. Slower counts rounds out of 16 with a positive
wall change. A series clears the [rule](method.md#timing-and-replay) if
at least 14 rounds agree with the median sign and its magnitude exceeds
the p90 repeat noise in percent. Both series must agree for a conclusion.

| Series | Loop | Rows | Label | A ns | B ns | Change | Q1 to Q3 | ABBA | BAAB | CPU | Noise | Slower | Series result |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | Full | 1 | Null | 8.240 | 4.626 | -43.83 | -44.12 to -43.12 | -43.86 | -43.61 | -43.83 | 3.72 | 0 | gain |
| 1 | Full | 1 | Text | 24.174 | 21.817 | -9.62 | -10.73 to -8.87 | -10.27 | -9.07 | -9.62 | 3.22 | 0 | gain |
| 1 | Full | 16 | Null | 95.102 | 58.127 | -38.60 | -39.24 to -38.43 | -38.76 | -38.54 | -38.56 | 3.07 | 0 | gain |
| 1 | Full | 16 | Text | 761.656 | 725.226 | -5.03 | -5.88 to -3.93 | -5.18 | -4.65 | -5.03 | 4.80 | 0 | gain |
| 1 | Control | 1 | Null | 7.632 | 3.018 | -60.48 | -60.72 to -60.25 | -60.43 | -60.50 | -60.48 | 4.25 | 0 | gain |
| 1 | Control | 1 | Text | 24.161 | 21.865 | -9.73 | -10.68 to -8.62 | -9.73 | -9.42 | -9.73 | 2.44 | 1 | gain |
| 1 | Control | 16 | Null | 82.326 | 58.414 | -29.08 | -29.61 to -28.39 | -28.87 | -29.73 | -29.08 | 2.92 | 0 | gain |
| 1 | Control | 16 | Text | 752.865 | 727.336 | -3.71 | -4.77 to -2.49 | -3.38 | -3.87 | -3.71 | 2.41 | 1 | gain |
| 2 | Full | 1 | Null | 8.227 | 4.602 | -43.17 | -44.00 to -42.64 | -43.60 | -43.00 | -43.17 | 3.27 | 0 | gain |
| 2 | Full | 1 | Text | 24.038 | 21.760 | -10.03 | -11.01 to -9.26 | -9.66 | -10.31 | -10.02 | 7.15 | 0 | gain |
| 2 | Full | 16 | Null | 94.254 | 58.146 | -38.36 | -38.86 to -38.01 | -38.36 | -38.45 | -38.35 | 2.04 | 0 | gain |
| 2 | Full | 16 | Text | 761.619 | 720.015 | -5.29 | -6.74 to -4.74 | -6.55 | -5.09 | -5.10 | 4.90 | 0 | gain |
| 2 | Control | 1 | Null | 7.599 | 2.998 | -60.60 | -61.08 to -60.35 | -60.60 | -60.62 | -60.60 | 13.81 | 0 | gain |
| 2 | Control | 1 | Text | 24.252 | 21.702 | -10.63 | -10.95 to -10.06 | -10.73 | -10.28 | -10.65 | 3.45 | 0 | gain |
| 2 | Control | 16 | Null | 81.398 | 57.933 | -28.94 | -29.27 to -28.62 | -28.90 | -29.10 | -28.94 | 1.68 | 0 | gain |
| 2 | Control | 16 | Text | 754.150 | 722.704 | -4.06 | -4.65 to -3.07 | -3.71 | -4.28 | -4.05 | 4.85 | 0 | open |

## Host activity

Both 100 ms series ran on logical CPU 6 of an Intel Core i7-7700K
on 28 December 2026. CPU 2 shares the core. Busy time excludes idle
and I/O wait. Load is the one-minute average at each boundary.

| Raw wall and thread times | UTC | CPU 6 busy | CPU 2 busy | Load |
|---|---|---:|---:|---|
| [Series 1](results/series-1/samples.csv) | 14:24:36–14:27:17 | 100% | 2.68% | 2.78 to 1.35 |
| [Series 2](results/series-2/samples.csv) | 14:27:22–14:30:04 | 100% | 1.37% | 1.54 to 1.42 |

All 1,024 launches are included. Per-case p90 time off CPU was at most
0.03%. Three launches in the first series and two in the second spent
over 1% of wall time off CPU, with maxima of 30.83% and 35.22%. The
pre-launch checks recorded no waits. They cannot exclude brief contention
or changes in clock speed.

## Allocations and releases

The [first](results/series-1/counts.csv) and [second](results/series-2/counts.csv)
series give identical counts for full and conditional cleanup. Each
cell shows allocations / requested bytes per read. Frees equal allocations
and reallocations are zero in all 64 samples. Neither single case adds
allocations. Each batch saves one 640-byte block.

| Rows | Label | A | B |
|---:|---|---:|---:|
| 1 | Null | 0 / 0 | 0 / 0 |
| 1 | Text | 2 / 38 | 2 / 38 |
| 16 | Null | 2 / 1280 | 1 / 640 |
| 16 | Text | 34 / 1888 | 33 / 1248 |

The count client separately verifies the number of row and block releases.
For example, the legacy null batch calls the row destructor 16 times in
the full loop and zero times in the control. Neither path has a label
allocation to free. On develop the batch drop releases all owned data
on both paths. Counts alone would miss the difference in calls.

## Verification

[Build records and instructions](results/provenance.json) include source
pins, tools, profiles, SHA-256 hashes, memory checks, linked code and
host readings. Both clean, locked releases used Rust and Cargo 1.93.1,
opt-level 3 for library and generator, GCC 15.2, binutils 2.46 and glibc
2.43. The C clients passed ASan/UBSan with leak detection against the
ordinary Rust releases. Separate Valgrind 3.26.0 runs had zero errors
and balanced whole-process allocations and frees, 7,934 on A and 7,518
on B. Both generated headers and wrappers matched Git. All six modern
generated files matched, all 26 release library tests passed and the
optimized original, migrated storage and full smoke clients passed.

Replay the measurements from the repository root with both commits
available. The [method](method.md#timing-and-replay) gives fresh build
and measurement commands.

```sh
python3 -B examples/bench-c-collections/shipped/reads/compare_reads.py
```

Measured for https://github.com/milyin/prebindgen/issues/1207.

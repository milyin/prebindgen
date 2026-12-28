# Initial series on CPU 2

The original unlabelled batch took 17.45% and 15.16% longer. Only the
second cleared the [rule](README.md#timing-and-checks). At matched
offsets neither retained nor direct comparisons resolved an unlabelled
difference. With labels present the original batch was faster in both
series. None of the matched gains cleared the rule in both.

The [first series](first/provenance.json) showed substantial time off
CPU. For unlabelled batches the p90 was 9.21% in the original workload
and 9.02% at offset 48. In the [second series](second/provenance.json)
compilers ran during the retained 48 group. Sibling activity reached
35.67% and off-CPU p90 reached 12.59% without labels and 23.82% with
labels. Direct 0 also saw high sibling activity. These are all the
samples, including the interruptions. We repeated the complete pair
of series on the same core and binaries when the host was quieter.
See the [repeat and column definitions](README.md#paired-results).

### First series

| Case | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | Off CPU | Slower / faster | p90 | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.650 | 4.735 | +1.31% | +1.37% | +1.20% | +1.83% | 0.03% | 11 / 5 | 9.20% | Open |
| Item | Present | 5.793 | 5.615 | -3.83% | -3.59% | -4.61% | -5.30% | 4.05% | 3 / 13 | 21.47% | Open |
| Batch | Absent | 18.787 | 22.110 | +17.45% | +18.24% | +17.45% | +16.66% | 9.21% | 14 / 2 | 34.88% | Open |
| Batch | Present | 33.718 | 26.354 | -21.93% | -21.46% | -22.46% | -22.18% | 0.04% | 0 / 16 | 19.26% | Faster |
| Batch 48 | Absent | 18.622 | 18.419 | -0.53% | -0.53% | -0.95% | -0.62% | 9.02% | 7 / 9 | 27.21% | Open |
| Batch 48 | Present | 33.486 | 29.643 | -11.20% | -11.54% | -10.89% | -11.06% | 0.07% | 2 / 14 | 26.08% | Open |
| Direct 48 | Absent | 16.684 | 16.364 | -1.41% | -0.93% | -1.57% | -1.72% | 0.01% | 5 / 11 | 13.95% | Open |
| Direct 48 | Present | 31.466 | 27.648 | -13.37% | -12.11% | -15.70% | -11.85% | 0.01% | 0 / 16 | 34.67% | Open |
| Length | Absent | 3.783 | 3.496 | -7.35% | -7.36% | -7.35% | -7.13% | 0.01% | 1 / 15 | 13.62% | Open |
| Length | Present | 3.763 | 3.482 | -6.64% | -7.11% | -6.22% | -7.07% | 0.01% | 2 / 14 | 17.58% | Open |
| Batch 0 | Absent | 21.698 | 21.919 | +3.36% | +3.32% | +4.68% | +3.15% | 0.10% | 11 / 5 | 31.73% | Open |
| Batch 0 | Present | 30.974 | 26.189 | -16.68% | -16.68% | -16.02% | -14.46% | 0.26% | 0 / 16 | 16.93% | Open |
| Direct 0 | Absent | 20.063 | 20.015 | -0.14% | +0.73% | -0.43% | -0.42% | 3.89% | 7 / 9 | 6.26% | Open |
| Direct 0 | Present | 28.378 | 24.246 | -14.39% | -13.40% | -14.91% | -14.39% | 0.07% | 0 / 16 | 16.42% | Open |

| Group | UTC | Start load | End load | Before, CPU / sibling | Sibling during |
|---|---|---|---|---:|---:|
| [original](first/original/samples.csv) | 07:20:47–07:22:09 | 2.95 / 5.17 / 4.96 | 3.31 / 4.75 / 4.82 | 9.24% / 6.48% | 6.49% |
| [retained-48](first/retained-48/samples.csv) | 07:22:14–07:22:52 | 3.21 / 4.70 / 4.81 | 2.86 / 4.45 / 4.72 | 2.81% / 2.80% | 7.37% |
| [direct-48](first/direct-48/samples.csv) | 07:22:57–07:24:03 | 2.71 / 4.39 / 4.70 | 2.80 / 4.04 / 4.55 | 2.02% / 1.80% | 8.71% |
| [retained-0](first/retained-0/samples.csv) | 07:24:08–07:24:48 | 2.73 / 4.01 / 4.54 | 2.74 / 3.84 / 4.46 | 7.43% / 2.43% | 4.83% |
| [direct-0](first/direct-0/samples.csv) | 07:24:58–07:25:35 | 2.55 / 3.76 / 4.42 | 2.36 / 3.58 / 4.34 | 3.20% / 2.40% | 2.50% |

### Second series

| Case | Labels | A ns | B ns | Wall | ABBA | BAAB | CPU | Off CPU | Slower / faster | p90 | Result |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| Item | Absent | 4.560 | 4.674 | +1.73% | +1.91% | +0.95% | +1.96% | 0.01% | 12 / 4 | 10.73% | Open |
| Item | Present | 5.724 | 5.381 | -4.35% | -3.12% | -7.54% | -4.91% | 0.03% | 4 / 12 | 12.41% | Open |
| Batch | Absent | 18.478 | 21.539 | +15.16% | +11.87% | +17.84% | +17.75% | 7.55% | 16 / 0 | 11.59% | Slower |
| Batch | Present | 33.441 | 26.110 | -21.78% | -21.50% | -22.36% | -22.08% | 0.06% | 0 / 16 | 13.33% | Faster |
| Batch 48 | Absent | 18.711 | 18.925 | +0.84% | +1.11% | +0.66% | +0.65% | 12.59% | 11 / 5 | 17.58% | Open |
| Batch 48 | Present | 33.605 | 30.152 | -10.00% | -9.96% | -10.11% | -10.00% | 23.82% | 3 / 13 | 45.06% | Open |
| Direct 48 | Absent | 16.353 | 16.326 | -0.22% | -0.24% | -0.04% | -0.23% | 0.04% | 5 / 11 | 1.09% | Open |
| Direct 48 | Present | 31.324 | 27.438 | -11.48% | -11.42% | -11.52% | -11.49% | 0.04% | 0 / 16 | 10.27% | Faster |
| Length | Absent | 3.776 | 3.464 | -7.85% | -7.85% | -7.69% | -7.85% | 0.02% | 2 / 14 | 21.64% | Open |
| Length | Present | 3.762 | 3.460 | -7.30% | -7.09% | -7.44% | -7.30% | 0.02% | 1 / 15 | 13.64% | Open |
| Batch 0 | Absent | 21.419 | 22.142 | +2.03% | +3.40% | +1.55% | +2.50% | 0.08% | 13 / 3 | 35.79% | Open |
| Batch 0 | Present | 29.869 | 26.122 | -13.06% | -12.55% | -13.12% | -13.07% | 0.02% | 0 / 16 | 4.61% | Faster |
| Direct 0 | Absent | 20.699 | 20.736 | -0.12% | -0.48% | -0.09% | -0.13% | 0.03% | 5 / 11 | 23.18% | Open |
| Direct 0 | Present | 28.440 | 24.436 | -14.50% | -14.89% | -13.97% | -14.51% | 0.02% | 0 / 16 | 16.14% | Open |

| Group | UTC | Start load | End load | Before, CPU / sibling | Sibling during |
|---|---|---|---|---:|---:|
| [original](second/original/samples.csv) | 07:25:40–07:27:01 | 2.33 / 3.55 / 4.33 | 2.59 / 3.35 / 4.19 | 4.84% / 3.23% | 2.56% |
| [retained-48](second/retained-48/samples.csv) | 07:27:06–07:27:42 | 2.46 / 3.31 / 4.17 | 3.80 / 3.47 / 4.18 | 1.60% / 2.83% | 35.67% |
| [direct-48](second/direct-48/samples.csv) | 07:30:13–07:31:18 | 4.16 / 4.30 / 4.43 | 2.13 / 3.66 / 4.20 | 5.31% / 8.27% | 5.65% |
| [retained-0](second/retained-0/samples.csv) | 07:31:53–07:32:32 | 1.91 / 3.43 / 4.10 | 1.72 / 3.19 / 3.99 | 8.40% / 6.45% | 5.05% |
| [direct-0](second/direct-0/samples.csv) | 07:32:37–07:33:13 | 1.66 / 3.15 / 3.97 | 1.91 / 3.05 / 3.91 | 5.00% / 8.87% | 20.12% |

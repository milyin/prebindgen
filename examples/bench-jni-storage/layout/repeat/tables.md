# Replacing 16 rows across the layout change

[Procedure and conclusions](README.md) · [Repeat totals](direct.csv) · [Earlier totals](../direct.csv)

Times are ns per public call. A precedes the change and B has the shared
layout. Positive paired changes mean B took longer. AB and BA split
adjacent pairs by launch order. Repeat columns give the median (maximum)
absolute percent change between launches of the same build in a round.

## Batches 1–9

### Repeat · 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| slice-null | 1 | 311.81 | 308.96 | -1.09 [-1.41, -0.28] | -1.04 | -0.76 | 0.53 (6.27) | 0.59 (3.31) | unresolved |
| slice-null | 2 | 311.97 | 308.81 | -0.92 [-1.40, +1.38] | -0.99 | -0.80 | 0.42 (6.14) | 0.42 (5.84) | unresolved |
| slice-text | 1 | 4387.53 | 4425.66 | +1.05 [+0.79, +1.53] | +1.37 | +0.63 | 0.49 (2.78) | 0.66 (16.68) | loss |
| slice-text | 2 | 4376.75 | 4432.25 | +1.10 [+0.34, +1.72] | +1.13 | +1.27 | 0.58 (2.19) | 0.72 (3.50) | loss |

### Earlier · 1–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| slice-null | 1 | 305.37 | 313.23 | +2.84 [+0.00, +9.51] | +1.99 | +3.66 | 1.69 (42.27) | 2.44 (38.37) | loss |
| slice-null | 2 | 303.13 | 310.18 | +2.79 [+0.54, +6.17] | +2.17 | +3.07 | 2.44 (23.10) | 2.18 (45.36) | loss |
| slice-text | 1 | 4422.60 | 4485.45 | +0.98 [-0.73, +2.59] | +1.43 | +1.49 | 1.69 (35.59) | 1.49 (39.11) | unresolved |
| slice-text | 2 | 4458.41 | 4487.52 | +0.12 [-3.37, +2.09] | +1.25 | +0.09 | 2.27 (76.94) | 1.86 (51.05) | unresolved |

## Batches 3–9

### Repeat · 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| slice-null | 1 | 312.15 | 309.48 | -0.96 [-1.21, +0.73] | -1.08 | -0.26 | 0.57 (6.27) | 1.24 (5.58) | unresolved |
| slice-null | 2 | 312.51 | 308.82 | -0.79 [-1.59, -0.14] | -1.09 | -0.52 | 0.70 (7.47) | 0.47 (5.97) | unresolved |
| slice-text | 1 | 4390.50 | 4439.40 | +1.23 [+0.59, +1.78] | +1.17 | +0.99 | 0.64 (2.34) | 0.72 (2.64) | loss |
| slice-text | 2 | 4385.66 | 4443.57 | +1.19 [+0.27, +1.93] | +1.08 | +1.27 | 0.73 (2.76) | 0.96 (10.91) | loss |

### Earlier · 3–9

| Case | Run | A ns | B ns | Change % [interval] | AB % | BA % | A repeat % | B repeat % | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| slice-null | 1 | 306.39 | 313.76 | +2.12 [-0.06, +4.08] | +1.11 | +3.31 | 2.86 (40.35) | 1.94 (46.27) | unresolved |
| slice-null | 2 | 303.56 | 310.02 | +3.13 [-0.06, +6.34] | +2.34 | +3.17 | 2.56 (79.30) | 2.62 (94.02) | unresolved |
| slice-text | 1 | 4442.59 | 4486.40 | +1.10 [-0.08, +2.74] | +0.61 | +1.91 | 1.01 (42.60) | 2.45 (35.39) | unresolved |
| slice-text | 2 | 4480.36 | 4483.22 | -0.16 [-5.70, +2.37] | +0.73 | +1.16 | 2.20 (76.12) | 1.67 (55.09) | unresolved |

## Interval endpoints before display rounding

Slower rounds have a positive mean log ratio. Ranks 4 and 13 are
percent changes, shown at full floating-point precision.

| Run | Batches | Case | Series | Slower rounds | Rank 4 | Rank 13 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Repeat | 1–9 | slice-null | 1 | 3/16 | -1.411123134298295 | -0.2752129859908667 |
| Repeat | 1–9 | slice-null | 2 | 4/16 | -1.4014076547177408 | 1.376464961829675 |
| Repeat | 1–9 | slice-text | 1 | 16/16 | 0.7869683506526488 | 1.528187478783995 |
| Repeat | 1–9 | slice-text | 2 | 14/16 | 0.3371665630239739 | 1.718012765011391 |
| Repeat | 3–9 | slice-null | 1 | 4/16 | -1.206699108137838 | 0.7314664674159513 |
| Repeat | 3–9 | slice-null | 2 | 3/16 | -1.5905526743946334 | -0.14470792733059815 |
| Repeat | 3–9 | slice-text | 1 | 15/16 | 0.594752206376666 | 1.775663138871119 |
| Repeat | 3–9 | slice-text | 2 | 15/16 | 0.2741277676567875 | 1.9343529494282756 |
| Earlier | 1–9 | slice-null | 1 | 13/16 | 0.0027210438452278268 | 9.51365886020185 |
| Earlier | 1–9 | slice-null | 2 | 13/16 | 0.5445011541889677 | 6.170953048673989 |
| Earlier | 1–9 | slice-text | 1 | 11/16 | -0.7250483748369456 | 2.589988646860329 |
| Earlier | 1–9 | slice-text | 2 | 8/16 | -3.3673247501867456 | 2.089613530586232 |
| Earlier | 3–9 | slice-null | 1 | 12/16 | -0.05786870156279411 | 4.082895852504726 |
| Earlier | 3–9 | slice-null | 2 | 12/16 | -0.05784967907230313 | 6.3365170513005 |
| Earlier | 3–9 | slice-text | 1 | 12/16 | -0.07746953827972443 | 2.7422206038303405 |
| Earlier | 3–9 | slice-text | 2 | 7/16 | -5.700301476403245 | 2.3728197037635526 |

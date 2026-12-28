# First four short attempts

The [checked scalar call](../../CallbackBench.kt#L67-L71) gave the expected
value on both Kotlin clients. The first two low-load blocks took a median
10.630 ns on 0.5.1 and 10.788 ns on reviewed develop. **These four pairs
cannot establish either a regression or parity.** The
[decision rule](../README.md#protocol-fixed-before-timing) requires two
complete series.

[Activity](activity.csv) and [raw batches](raw.csv) cover 16 fresh JVMs,
720 timed batches including all five cases, and 16 sinks of 4,750,000.
The initial ABBA and BAAB blocks passed. Both attempts at block 3 (ABBA)
exceeded the outside CPU limit. The second also exceeded the sibling
and peak limits. Both remain in the data with `quiet=0`. Keep these
attempts together if resuming with the same binaries. On a new build,
start both series from the beginning and keep these data separate.

| Accepted blocks | A ns | B ns | Paired change % | A first % (B wins) | B first % (B wins) | A absolute repeat % | B absolute repeat % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1–2 | 10.630 [10.557, 10.697] | 10.788 [10.746, 10.842] | +1.488 [+0.463, +2.701] | +1.488 (0/2) | +1.582 (0/2) | 0.461 [0.430, 0.492] | 0.452 [0.397, 0.506] |

Values are medians with minima and maxima in brackets. Replay this
incomplete sample from the repository root with the following command.

```bash
cd examples/bench-callbacks/echo
python3 -B - <<'PY'
from pathlib import Path
from results import replay, summarize
groups = replay(Path('initial'))
assert list(groups) == [('short', 1)] and len(groups['short', 1]) == 2
summarize('1–2', groups['short', 1])
PY
```

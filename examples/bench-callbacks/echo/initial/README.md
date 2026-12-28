# First seven short attempts

The [checked scalar call](../../CallbackBench.kt#L67-L71) gave the expected
value on both Kotlin clients. The first four low-load blocks took a median
10.617 ns on 0.5.1 and 10.821 ns on reviewed develop. **These eight pairs
cannot establish either a regression or parity.** The
[decision rule](../README.md#protocol-fixed-before-timing) requires two
complete series.

[Activity](activity.csv) and [raw batches](raw.csv) cover 28 fresh JVMs,
1,260 timed batches including all five cases, and 28 sinks of 4,750,000.
The initial ABBA and BAAB blocks passed. Two attempts at block 3 (ABBA)
and the first attempt at block 4 (BAAB) exceeded the outside CPU limit.
The last two of these also exceeded the sibling and peak limits. All three
remain in the data with `quiet=0`. Both rescheduled blocks passed. The
artifact hashes matched before and after the seven attempts.

All eight accepted pairs favoured 0.5.1, including four in each order.
The median difference exceeds the observed median absolute repeat changes
for these four blocks. This is only half of the first series. There is
no independent second series or isolated long control here. Keep this
sample separate from a fresh run on different binaries.

| Accepted blocks | A ns | B ns | Paired change % | A first % (B wins) | B first % (B wins) | A absolute repeat % | B absolute repeat % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1–4 | 10.617 [10.554, 10.750] | 10.821 [10.746, 10.941] | +1.798 [+0.463, +3.078] | +1.725 (0/4) | +2.453 (0/4) | 0.461 [0.341, 1.864] | 0.452 [0.031, 0.571] |

Values are medians with minima and maxima in brackets. Replay this
incomplete sample from the repository root with the following command.

```bash
cd examples/bench-callbacks/echo
python3 -B - <<'PY'
from pathlib import Path
from results import replay, summarize
groups = replay(Path('initial'))
assert list(groups) == [('short', 1)] and len(groups['short', 1]) == 4
summarize('1–4', groups['short', 1])
PY
```

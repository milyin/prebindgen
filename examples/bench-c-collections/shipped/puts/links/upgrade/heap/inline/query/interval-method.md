# Reproduce the four-launch activity check

The query sampler records activity around every group of four launches.
The prior rule admits a whole series when average sibling activity stays
below 10%. A short burst can still delay one release in that series. The
fresh comparison keeps the existing rules and also checks every recorded
interval for both labels.

## Build and verify

Use the pins, lock, toolchain, source lengths and commands in [the query
method](method.md) through `clients.py prepare`. Do this before waiting
for a quiet host. The preparation uses the existing heap and control
clients and their ownership and clear checks. It verifies the actual
loaded library with `dladdr` and file identity. It checks generated
bindings against the pins and records the entry and Rust helper
instructions and positions. The optimized and separate ASan/UBSan
checks use the same release libraries. The separate allocation rows for
each writer have balanced frees and 0, 1 or 33 allocations for empty,
16-row null and 16-row text writes respectively.

The heap source filename can affect bytes outside the timed loop.
The query audit compares the calibration and timed instructions to the
original, then checks the linked `.text` across lengths within a run.
A rebuild in a different directory can change a whole-file digest.
Compare the recorded hashes and positions before interpreting a timing
difference across runs.

## Collect

Give Zenoh Java and Kotlin first use of the host. After their runs,
select one free SMT core and keep that logical CPU for the comparison.
The fresh collection used CPU 2 with sibling CPU 6. Both logical CPUs must
be below 10% busy over the five seconds before each attempt. A failed
quiet start exits with status 2 before timing any launches. A call also
pauses with status 2 after its attempt budget if more series are needed.
Rerun the same command with the same CPU and prepared directory to
resume. Completed attempts, including exclusions, keep their original
numbers. A process stopped during a series leaves its staging files
under `$ROOT/run/partial` and resumes from the last complete attempt.

```sh
python3 -B intervals.py sample "$ROOT/run" --cpu 2 --max-attempts 1
python3 -B intervals.py replay "$ROOT/run/interval-results"
```

Each series uses the original seed 989, nominal 100 ms setting and 16
rounds. For each round, the seed determines label order. Each label has
its own group of four launches. Even rounds use ABBA and odd rounds use
BAAB, with A for 0.5.1 and B for the query merge. A group begins at its
host snapshot just before slot 0 and ends at the next snapshot. The
last group ends at the final snapshot. Counts run outside timing.

For each interval and the whole series, sibling activity is
`1 - Δidle / Δticks` from `/proc/stat`. Eligibility uses integer tick
differences, so exactly 10% is excluded. Both labels share the same
series decision. A single busy interval excludes the whole attempt.
Latency, sign agreement and repeat variation play no part in collection.
The first two series per caller and source length that pass the host
rules become the fresh comparison. The table also shows the first two
attempts on the same data that meet the prior whole-series rule.

For a paused collection, the following verifies complete attempts and
withholds two-series decisions.

```sh
python3 -B intervals.py replay "$ROOT/run/interval-results" --partial
```

Each attempt stores raw wall and thread times and call counts in
`samples.csv`, both CPUs' cumulative ticks in `host.csv`, separate
allocation checks in `counts.csv` and start stamps and hashes in
`window.json`. The replay checks every complete attempt, including
exclusions. It reports both order medians, thread and wall results,
repeat p90, sign counts and which intervals failed the limit. The
verdicts use the same unrounded paired wall rule as the historical
replay. A direction needs at least 14 agreeing signs and magnitude
strictly larger than repeat p90 in each of two series, with the same
direction both times.

## Replay the archive

Run in this directory with the Git history for both pins. Positive
changes mean slower on the query merge. The historical table applies
the new eligibility as a retrospective check and retains the original
whole-series decisions.

```sh
set -eo pipefail
python3 -B -m unittest -q test_intervals test_query
python3 -B audit_query.py --links-only | diff -u links.md -
python3 -B audit_query.py | diff -u tables.md -
python3 -B intervals.py replay --historical | diff -u interval-history.md -
python3 -B intervals.py replay --partial | diff -u interval-tables.md -
```

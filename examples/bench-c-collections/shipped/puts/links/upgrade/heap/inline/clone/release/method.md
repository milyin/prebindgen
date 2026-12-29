# Reproduce the direct Kotlin comparisons

Use the repository root, Bash, Python 3.11 or newer and Git history
for both commits in [pins](pins). To replay the tables and tests without
building or timing a JVM, run the following commands. The hint test
reconstructs disposable trees with a temporary Git index.

```sh
set -eo pipefail
here=examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/clone/release
python3 -B "$here/study.py" | diff -u "$here/tables.md" -
(cd "$here" && python3 -B -m unittest -q test_study)
(cd "$here/../hint" && python3 -B replay.py | diff -u tables.md - && python3 -B -m unittest -q test_hint)
(cd "$here/../jni" && python3 -B tables.py | diff -u tables.md - && python3 -B -m unittest -q test_tables)
(cd "$here/.." && python3 -B audit_clone.py | diff -u tables.md - && python3 -B -m unittest -q test_clone)
```

## Freeze the inputs

A is 0.5.1. B is the original develop commit at `e8eb363d`. D is the
hinted Git tree at `47276e60`. These letters describe builds in the
manifest, layout and load records. The earlier hint study used A for
a different tree. No comparison here uses that unhinted trial.

Use upstream Linux x86-64 rustc 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`), binutils 2.46, Kotlin/JVM 2.1.0 and Temurin 17.0.21.1+2.
Choose an empty absolute directory with an 86-byte name for `ROOT`.
Populate its cache with the registry for the
[historical lock](../../../../../../../../../bench-jni-storage/A.lock.snapshot)
and [integrated lock](../../integrated/method.md#resolve-and-build).
The build checks 106 bytes for the shared source path and 92 for Cargo
home. Use a clean environment without compiler or profile overrides.

```sh
export ROOT CARGO_HOME="$ROOT/cache" LC_ALL=C
out="$ROOT/inline-row-jni"
bash "$here/build.sh" "$out"
git diff 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a 47276e60cb811d0556a6f8c14446cb30e0584823
python3 -B "$here/linked.py" "$out" > "$out/entries.txt"
diff -u "$here/entries.txt" "$out/entries.txt"
bash "$here/check.sh" "$out"
diff -u "$here/checks.txt" "$out/checks.txt"
(cd "$out" && sha256sum -c sha256.txt)
```

[Build](build.sh) calls the [hint builder](../hint/trees.py) and checks
its three tree identifiers. Only the explicit row clone gained the
inline attribute relative to the first trial. Each fresh A, B and D
archive occupies the same directory in turn. All use three jobs,
incremental builds disabled, `cargo tree --locked --offline -p perftest-kotlin`
and `cargo build --release --locked --offline --config profile.release.build-override.opt-level=3 -p PACKAGE`
for perftest-kotlin followed by perftest-c. The dependency listings
replace the source directory with WORK. A has 138 lines. B and D have
141 identical lines. Clean archives supply the original files for
comparison with A's regenerated bindings. B and D must match Git and
each other for both generators.

[Inspection](linked.py) adds the legacy names to the
[hint inspector](../hint/entries.py). It follows direct branches and
RIP-relative slots with relative relocations via nm, readelf and objdump.
[Entries](entries.txt) shows hexadecimal addresses, decimal byte sizes,
the first 12 hex digits of SHA-256 over instruction offsets and normalized
text, and selected destinations with hexadecimal call offsets. The
normalization ignores address displacements and external addresses.
It keeps local branch offsets. Inspect any difference before timing.
Register-indirect targets and execution counts are outside this check.
Library hashes can vary with paths even when these listings match.

[Caller checks](check.sh) run the caller phase of the
[integrated JNI harness](../jni/prepare.sh), including the layout
probe and its checked preflights. The historical API needs its own
imports and closed-state accessor. Both modern builds share the same
two timed jars. The checks require timed sources and jars to match the
earlier JNI study and verify the modern jars against the hint archive.

Separate `-Xcheck:jni` launches run [snapshots](../../../../../../../../../bench-jni-storage/getters/Snapshots.kt),
[reuse](../jni/Reuse.kt) and [callback recovery](../../../../../../../../../bench-jni-storage/layout/Recovery.kt)
on all three libraries. They check distinct objects, replacement, list
reversal and clearing, independent rows after storage closes, null,
empty, Unicode and embedded NUL labels, 100 consuming writes per label,
a borrowed write and retry after callback exceptions. Both modern
builds also run the same shipped storage smoke jar, including malformed
packed input and retained item and batch deliveries. [Checks](checks.txt)
contains success markers and expected exception messages.

## Collect the five comparisons

The host ran Linux 7.0.0-56-generic x86-64, Intel Core i7-7700K,
powersave governor with turbo enabled, glibc 2.43 and Python 3.14.9.

```sh
python3 -B "$here/study.py" --time "$out"
(cd "$out" && sha256sum -c sha256.txt)
```

[Study](study.py) calls the [same runner](../jni/compare.py) on
one frozen set of builds. It checks the [manifest](sha256.txt) before
timing and after each attempt. It resumes completed attempts, refuses
incomplete ones and repeats a whole comparison if the host rule fails.
Keep every numbered directory's CSVs under `results/`, together with
the new pins, layout.csv, checks.txt, entries.txt and sha256.txt beside
`results/`. Run the replay command there to produce matching tables.

The host and CPUs 0 and 4 must each be at least 80% idle over 15 seconds
before a run. The [sampler](../../../../../../../../../bench-jni-storage/layout/isolation/load.sh)
on CPU 2 records CPU ticks, load and process counts about every two
seconds. Exclude an attempt if any sample sees a compiler, Cargo or
a second JVM, or if CPU 0 (CPU 4's sibling) is below 80% idle between
the first and last samples. Brief interference can escape this filter.

Each attempt starts two checked preflight JVMs followed by 128 fresh
unchecked JVMs in series. The [load audit](../hint/loads.py) orders
HotSpot logs by distinct modification times, checks each resolved
library path against the schedule and records its hash. Directory names
beginning with B refer to pinned develop as control, A to 0.5.1.
**Within raw batch rows and launch orders**, A is always the control
and B the hint. The load files use the actual build letters instead.

The [fixed protocol](../../../../../../../../../bench-jni-storage/README.md#protocol-fixed-before-timing)
pins the JVM to CPU 4 with G1, a fixed 256 MiB heap, two active processors
and `-Xbatch`. Each 16-round series alternates ABBA and BAAB. Series
two starts BAAB. Each launch alternates null and `hello, payload` first
over ten warmups and nine measured passes. Put results are checked
outside timing. Reads and callbacks contribute to a checked sink.

* Mixed times 16,000 calls each to take, get and retained item delivery,
  then 1,000 each to slice put, vector get and retained batch delivery
  on 16 rows.
* Writes times 16,000 consuming writes followed by 16,000 borrowed
  writes per label, using the loops in [Controls.kt](../../../../../../../../../bench-jni-storage/take/Controls.kt).
  The case called read is `storagePutByRead`.
* Isolated slice times only 1,000 replacements of 16 rows per label.

[Replay](study.py) verifies the inputs, host decisions, schedules,
loaded hashes, cases, sinks and batches. It reuses the [hint tables](../hint/replay.py)
and [estimator](../../../../../../../../../bench-jni-storage/summarize.py)
separately over batches 1–9 and 3–9. Take median ns per call per JVM,
average the two adjacent log ratios per round, then convert the median
and sorted ranks 4 and 13 of the 16 scores to percentages. AB and BA
show the median changes by first launch in each adjacent pair.
Repeats are median and maximum absolute percent differences between
same-build launches in a round. A gain or loss requires both order
medians and the entire interval on the same side of zero in both series
and both windows. No outliers are dropped. Intervals apply per case.
The overlapping windows check sensitivity to the first two batches.

To keep the CSVs and replay fresh results in a separate copy of the
study, choose an unused sibling name. The existing studies stay intact.

```sh
fresh="$here/../fresh-release"
mkdir "$fresh" "$fresh/results"
cp "$here/"{study,linked,test_study}.py "$fresh/"
cp "$out/"{pins,entries.txt,checks.txt,layout.csv,sha256.txt} "$fresh/"
for run in "$out"/[AB]-*-*; do
    dest="$fresh/results/${run##*/}"
    mkdir "$dest"
    cp "$run"/*.csv "$dest/"
done
python3 -B "$fresh/study.py" > "$fresh/tables.md"
(cd "$fresh" && python3 -B -m unittest -q test_study)
```

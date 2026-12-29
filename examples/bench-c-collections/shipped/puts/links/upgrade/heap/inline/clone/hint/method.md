# Reproduce the inline row comparison

Run from the repository root with Bash, Python 3.11 or newer and Git
history for the [original base](https://github.com/milyin/prebindgen/commit/e8eb363dbeeb89c628245961915b66d32c1f45b2).
These checks replay the archived measurements without launching Java.
The tree test writes disposable Git objects with a temporary index.

```sh
set -eo pipefail
here=examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/clone/hint
python3 -B "$here/replay.py" | diff -u "$here/tables.md" -
(cd "$here" && python3 -B -m unittest -q test_hint)
(cd "$here/../jni" && python3 -B tables.py | diff -u tables.md - && python3 -B -m unittest -q test_tables)
(cd "$here/.." && python3 -B audit_clone.py | diff -u tables.md - && python3 -B -m unittest -q test_clone)
```

## Builds and caller checks

The [pins](pins) identify three modern builds. B is the original develop
commit. A is the [first label-first tree](../build_clone.py), previously
called D. D here is the new hinted tree. [The builder](trees.py) verifies
the entire file and the one-file diff. The only A-to-D edit is the new
attribute on the explicit Clone method. Both getter attributes and the
ordinary slice writer stay in place.

Use Linux x86-64, upstream Rust 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`), binutils 2.46, Kotlin/JVM 2.1.0 and Temurin 17.0.21.1+2.
Choose an empty absolute directory with an 86-byte name for `ROOT`.
Use a populated Cargo registry cache or the fetch step from the
[integrated study](../../integrated/method.md#resolve-and-build).
The measured source and Cargo home names were 106 and 92 bytes.

```sh
export ROOT CARGO_HOME="$ROOT/cache" LC_ALL=C
out="$ROOT/inline-row-jni"
bash "$here/build.sh" "$out"
git diff 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a 47276e60cb811d0556a6f8c14446cb30e0584823
python3 -B "$here/entries.py" "$out" > "$out/entries.txt"
diff -u "$here/entries.txt" "$out/entries.txt"
bash "$here/check.sh" "$out"
(cd "$out" && sha256sum -c sha256.txt)
```

[Build](build.sh) extracts fresh archives at one path, in B, A, D order.
Each uses the same integrated lock, three jobs and no incremental builds.
It runs `cargo tree --locked --offline -p perftest-kotlin`, then
`cargo build --release --locked --offline --config profile.release.build-override.opt-level=3 -p PACKAGE`
for perftest-kotlin followed by perftest-c. It compares all generated
files to Git and across builds. The [manifest](sha256.txt) includes the
141-line dependency trees with the archive root replaced by WORK.

[Inspection](entries.py) uses nm, readelf and objdump to report symbol
starts, sizes and selected calls. Like the [JNI inspection](../../../../../../../../../bench-jni-storage/getters/isolation/hints/entries.py),
it resolves direct branches and RIP-relative slots with relative
relocations. The shape is the first 12 hex digits of SHA-256 over
instruction offsets and text, retaining local branches and ignoring
address displacements and external addresses. Register-indirect targets
and execution counts are outside this check. Whole-file hashes can vary
with paths and placement. Investigate any listing change before timing.
The checks require the separate clone and calls in A, their absence in D
and the compact writer in both A and D for both libraries.

[Check](check.sh) builds the modern caller from the [prior workloads](../jni/method.md),
checks the timed source hashes, and shares the same jars across all
three libraries. It links the [layout probe](../../../../../../../../../bench-jni-storage/layout/layout.rs)
against each release fixture. Separate `-Xcheck:jni` launches run the
snapshot, callback recovery, [reuse](../jni/Reuse.kt) and shipped storage
smoke callers on all three builds. They cover separate row identities,
null, empty, Unicode and embedded NUL labels, reversed and cleared
inputs, replacement, empty clearing, snapshots after close, repeated
consuming and borrowed writes, retained callbacks, malformed input
and recovery from expected exceptions.

## Direct paired timing

The host ran Linux 7.0.0-56-generic on an Intel Core i7-7700K with the
powersave governor and turbo enabled, glibc 2.43 and Python 3.14.9.
The [original runner](../jni/compare.py) takes build names from the
output directory. Here the B-prefixed runs compare pinned develop to
the hint and the A-prefixed runs compare the first trial to the hint.
In the raw timing columns and launch orders, A always means the
directory's control and B always means the hint. The load files use
the actual build names from the pins.

```sh
python3 -B "$here/../jni/compare.py" "$out"
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$here/loads.py" "$out"
python3 -B "$here/replay.py" "$out" > "$out/tables.md"
```

Before every attempt the host, CPU 4 and its sibling CPU 0 must each
be at least 80% idle over 15 seconds. The sampler on CPU 2 records
ticks, processes and load about every two seconds. Any sampled compiler,
Cargo or second JVM, or sibling idle below 80% between the first and
last sample, excludes the entire attempt. The runner retains all rounds
and repeats the comparison. Sampling can miss brief interference.
Restart skips completed comparisons and stops at an incomplete attempt.

The [fixed protocol](../../../../../../../../../bench-jni-storage/README.md#protocol-fixed-before-timing)
uses two checked preflight JVMs per attempt and then 128 fresh unchecked
JVMs pinned to CPU 4. Each uses G1, a fixed 256 MiB heap, two active
processors and `-Xbatch`. Each 16-round series alternates ABBA and BAAB.
Series two starts in the opposite order. The runner checks library
identities and hashes. [Load verification](loads.py) orders each attempt's
130 HotSpot logs by distinct modification times after serial execution,
checks each resolved path and records the corresponding hash without
machine-specific paths.

Each JVM alternates null and `hello, payload` first across ten warmup
and nine measured passes. Isolated slice batches replace 16 rows 1,000
times. Mixed batches run take, get and retained item delivery 16,000
times each, then slice, vector get and retained batch delivery 1,000
times each. The separate write control runs take and borrowed write
(`read`) 16,000 times each. Stored values are checked outside timing.
Reads and deliveries feed a checked sink.

[Replay](replay.py) checks identities, host decisions, schedules, sinks,
cases and batch counts. It applies the project estimator to batches 1–9
and 3–9 separately. Take the median ns per call within each JVM, average
the two adjacent log ratios per round and convert the median and ranks
4 and 13 of the 16 scores to percentage changes. The two order columns
show median changes by first launch. Repeats show median and maximum
absolute percentage differences between the same build's two launches
per round. A gain or loss requires both order medians and the entire
interval on the same side of zero in both series and both windows.
No rounds or outliers are dropped. Intervals are per case, and the two
overlapping windows are a sensitivity check.

For a new archive, keep pins, layout.csv, entries.txt and sha256.txt
beside the new tables and copy every numbered directory's CSVs into
`results/<directory name>` there.

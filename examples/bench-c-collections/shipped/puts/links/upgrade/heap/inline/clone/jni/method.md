# Reproduce the Kotlin Clone trial

Use Bash and Python 3.11 or newer from the repository root. The first
block checks the archived samples without starting a JVM.

```sh
set -eo pipefail
here=examples/bench-c-collections/shipped/puts/links/upgrade/heap/inline/clone/jni
python3 -B "$here/tables.py" | diff -u "$here/tables.md" -
(cd "$here" && python3 -B -m unittest -q test_tables)
```

## Build and check

In [pins](pins), A is 0.5.1, B is the unchanged develop base
`e8eb363dbeeb89c628245961915b66d32c1f45b2` and D is its disposable
label-first Git tree. Develop in the tables always means B. Later
work on held queries and the merge of the C study are outside the
two modern archives.

Use an unused absolute directory name for `out`, Git objects for the
two release [pins](pins) and a populated Cargo cache. The
[integrated setup](../../integrated/method.md#resolve-and-build)
describes the lock correction. The build imports the [C trial
builder](../build_clone.py), checks the resulting tree ID and creates
all three clean Git archives in turn under the same name. The measured
source directory name was 97 bytes long and Cargo home was 19 bytes.
Paths and linker layout can affect whole-library hashes.

```sh
export CARGO_BUILD_JOBS=6
LC_ALL=C bash "$here/prepare.sh" "$out"
bash "$here/entries.sh" "$out" > "$out/entries.txt"
diff -u "$here/entries.txt" "$out/entries.txt"
(cd "$out" && sha256sum -c sha256.txt)
```

[Preparation](prepare.sh) uses `cargo tree --locked --offline` and
`cargo build --locked --offline --release -p perftest-kotlin`, with
incremental compilation disabled. A uses the historical
[A lock](../../../../../../../../../bench-jni-storage/A.lock.snapshot).
B and D use the same lock with the missing dependency on syn 2.0.119.
Their 141-line trees matched. The [manifest](sha256.txt) includes
the locks, trees with the archive root replaced by WORK, row sources,
jars, caller sources and libraries. B and D share the exact same
benchmark and write-control jars.

The [layout checks](../../../../../../../../../bench-jni-storage/layout/check.sh)
compare A's regenerated sources with Git and both modern generated
trees with each other and the checked-in Rust and Kotlin. They link a
probe against each release fixture. All three [rows](layout.csv)
are 40 bytes, alignment 8, offsets 0/8/16/24/32. The [symbol check](entries.sh)
extends the existing x86-64 inspection to the explicit row and String
clones. It follows direct branches and RIP-relative slots with relative
relocations. The hashes describe normalized instructions. Register
targets and actual execution counts are outside this static check.

Separate `-Xcheck:jni` launches exercise recovery, [snapshots](../../../../../../../../../bench-jni-storage/getters/Snapshots.kt)
and [caller reuse](Reuse.kt) on all three builds. They check distinct
snapshots, mixed null, empty, Unicode and embedded NUL labels, empty
clearing, replacement, lifetime after close and retries after exceptions.
The input list is reversed and cleared before readback. For each of
five labels the same ID 42, sequence 7 row survives 100 consuming
writes and a borrowed write. The trial also runs the shipped storage
smoke client including malformed packed input, retained batches,
20,000 retained item deliveries and expected callback failures.
All passed without JNI warnings.

## Time the complete calls

The host was Linux 7.0.0-56-generic x86-64, Intel Core i7-7700K,
powersave governor with turbo enabled, glibc 2.43, binutils 2.46,
Python 3.14.9, upstream rustc 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`), Kotlin/JVM 2.1.0 and Temurin 17.0.21.1+2.

```sh
python3 -B "$here/compare.py" "$out"
(cd "$out" && sha256sum -c sha256.txt)
python3 -B "$here/tables.py" "$out" > "$out/tables.md"
```

[Compare](compare.py) runs the existing [JVM protocol](../../../../../../../../../bench-jni-storage/README.md#protocol-fixed-before-timing).
Before each attempt the host, CPU 4 and its sibling CPU 0 must each
be at least 80% idle over 15 seconds. The [sampler](../../../../../../../../../bench-jni-storage/layout/isolation/load.sh)
on CPU 2 records load, CPU ticks and processes about every two seconds.
A compiler, Cargo, a second JVM in any sample or less than 80% sibling
idle between first and last samples excludes the whole attempt.
The runner retains both series and retries that comparison. It skips
completed comparisons on restart and stops on an incomplete directory.
Sampling can miss short interference.

Each comparison starts a checked preflight on each side. Timing uses
128 fresh unchecked JVMs pinned to CPU 4 with G1, 256 MiB fixed heap,
two active processors and `-Xbatch`. HotSpot library logs verify 65
loads of each expected library including preflight. The runner checks
the manifest before timing and after each attempt. In the raw CSVs A
means the baseline named by the directory prefix, B means trial D.
Each of two 16-round series alternates ABBA and BAAB, with opposite
starting orders. All launches do ten warmups and nine measured passes
alternating the first label. Text is `hello, payload`.

* Slice times only 1,000 calls replacing 16 rows per batch.
* Mixed runs take, get and retained item delivery 16,000 times each,
  then slice, vector get and retained batch delivery 1,000 times each.
  Reads and deliveries contribute to a checked sink.
* Writes extracts the take and borrowed write loops from
  [Controls.kt](../../../../../../../../../bench-jni-storage/take/Controls.kt).
  Each batch has 16,000 calls. The case named read is a write through
  `storagePutByRead`. All workloads check stored values outside timing.

[Replay](tables.py) validates the schedule, cases, batches, host rule
and load hashes. It uses the project estimator independently over batches
1–9 and 3–9. Per launch take median ns per call, then average the two
adjacent log ratios per round. Report the median of 16 scores and ranks
4 and 13 as percentages. A direction requires both order medians and
the entire interval to agree in both series. Repeat columns show the
median and maximum absolute percentage change between same-build
launches within a round. No rounds or outliers are removed. These
intervals apply per case and do not provide simultaneous coverage.

For an archive with the same relative links as this one, copy the CSVs
from each numbered comparison directory into `results/<directory name>`
beside the new tables, keeping the new `sha256.txt` alongside the tables.
`entries.sh` uses the observed instruction offsets for the two excerpts.
If a rebuild moves an instruction, check the fresh symbol listing and
disassembly before interpreting any difference.

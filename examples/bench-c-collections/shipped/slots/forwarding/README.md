# Borrowing one unlabelled row from C

A C caller keeping its row while storing a copy still sees a gap in
the measured medians. In the first quiet series, an unlabelled
`storage_put_by_read(s, &p)` took 10.42 ns on 0.5.1. The migrated call
`labelled_storage_put_by_read(s, &p)` took 10.89 ns on integrated develop.
These controls compare both wrappers at matching offsets while keeping
clone, replacement and drop work fixed.

**The public comparison remains unresolved in this rebuild.** The
[previous measurements](../recovery) cleared the rule twice at +5.22%
and +3.94%. The new paired changes were +4.33% and +4.90%, with both
orders positive and 31 of 32 rounds slower. Only the first change
exceeded repeat noise. The second result cannot establish parity.

| Shared null write | 0.5.1 ns | develop ns | Wall | CPU | ABBA | BAAB | Slower | Repeat p90 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Series 4 | 10.42 | 10.89 | +4.33% | +4.28% | +4.12% | +4.53% | 15/16 | 3.84% |
| Series 5 | 10.42 | 10.91 | +4.90% | +4.88% | +4.71% | +5.06% | 16/16 | 5.34% |

**Other public calls.** No other slot comparison cleared the rule
twice. In particular, the null vacant getter showed +10.69% and
+11.27%, clearing only in series 5. On these normal links, the
16-row slice write without labels improved by 17.12% and 17.34%.
Its Rust entry moved to offset 0 from offset 48 in the earlier
[placement study](../../puts/placement). The text slice remains
unresolved. Weighted callback dispatch without labels took 18.91%
and 18.05% longer, while the text batch improved by 21.80% and 21.49%.
These are separate workloads. They do not establish the cause of the
shared write gap.

## Where the gap could come from

**No safe source change demonstrated.** The writer instructions match
in both releases after accounting for relocations. With the caller,
entry and writer at matched offsets, the largest absolute change across
ABIs was 0.88% for direct calls and 1.49% for generated calls. Neither
comparison cleared the rule at any offset. Below are paired wall changes
in series 4 / 5. The last two columns compare entries calling the very
same Rust body within each diagnostic library.

| Entry / writer | Generated, develop vs legacy | Direct, develop vs legacy | Legacy direct vs generated | Develop direct vs generated |
|---|---:|---:|---:|---:|
| 0 / 0 | +1.41 / +0.56% | −0.37 / +0.23% | −3.47 / −4.66% | −5.35 / −5.12% |
| 0 / 32 | +0.89 / +1.25% | −0.88 / +0.20% | −0.67 / −0.79% | −1.83 / −1.52% |
| 32 / 0 | −1.49 / −1.01% | +0.23 / +0.29% | −6.03 / −5.47% | −4.21 / −4.20% |
| 32 / 32 | −0.16 / +0.13% | −0.45 / +0.52% | −1.83 / −1.91% | −1.57 / −1.61% |

The observed direct vs generated medians varied with writer position. With the writer at 0, bypassing the develop
wrapper cleared noise only in series 5. Legacy also shows a difference
at 0 despite lacking the modern panic boundary. At writer offset 32
all four within-library comparisons in both series were under 2% in
magnitude. A single wrapper cost would be misleading.

The [opposite-offset comparisons](offsets.md) use the same launches.
Using the release offsets for entry and writer, the direct develop call
at 32 measured +4.71% and +5.20% against legacy at 0. After swapping,
the direct **legacy** call at 32 measured +4.94% and +4.48% against
develop at 0. Only the last result cleared noise. Moving the writer
alone on develop with the direct entry fixed at 32 gave +4.21% and
+4.44%, below 4.88% and 4.47% noise. Moving just that entry with the
writer at 32 gave +0.07% and +0.49%.

Placement is a plausible contributor even without either generated
wrapper. No diagnostic difference cleared the rule twice. The normal
caller positions also differ, and the diagnostic links cannot isolate
every address or the cost of panic handling alone. Forcing a position
or changing shared panic handling would have risks for other callers
without a demonstrated benefit here. The shipped code is unchanged.

## What runs

The [slot caller](../slots.c) seeds storage and reuses a valid input.
Both releases allocate a new 40-byte vector element, copy the five
fields, drop the previous contents and install the new vector. With a
label, both also clone the box and its bytes. The caller retains the
original. [The ownership test](../../../../perftest-c/src/labelled/owned.rs)
changes the caller's string after the write and checks the stored bytes.
The updating call stores sequence 73 before advancing the caller to 74.

The linked C loops increment a counter, copy the same two argument
registers, call through the GOT, compare and branch back. In the normal
links the call instructions are 16 bytes apart. Hexadecimal addresses
below are relative to the corresponding executable or library.

| Release | C call | Generated entry | GOT slot | Rust writer | Rust slice writer | C weighted batch |
|---|---:|---:|---:|---:|---:|---:|
| 0.5.1 | 1bea | 9900 | 55bf0 | a580 | a320 | 1d30 |
| develop | 1bfa | 4e220 | d8278 | 611a0 | 60f40 | 1d40 |

The old entry saves RBX, reserves 48 bytes and tests both pointers.
The [new entry](../../../../perftest-c/generated/labelled.rs) saves R15,
R14 and RBX, reserves 48 bytes and calls the writer directly through
its GOT slot. It retains the panic boundary. Neither wrapper builds
a temporary input. Both restore their frames on success.

All ten writer bodies (two normal and eight diagnostic) have the same
452 bytes after masking the four-byte displacements of RIP-relative
references and direct calls. Registers and branch distances remain
in the comparison. The allocation of 40 bytes precedes the label test
at +0x4c. A null label skips to +0xaa. Stores at +0xad through +0xbb
populate the new block. The old row loop checks the label at +0x109,
then frees the buffer at +0x144 for a nonzero capacity. This comparison
does not cover external callees or the cost of reaching them.

## Controls

[prepare.py](prepare.py) builds clean archives of
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
and [integrated develop](https://github.com/milyin/prebindgen/commit/bde263d67858c791d69845c856d275720c21caf5).
Only disposable copies receive a direct C ABI entry taking Rust
references. It accepts valid loans only. Each direct entry pushes RAX,
calls the same Rust writer as its generated counterpart, pops and
returns. It omits the old pointer checks or the new panic machinery.
The probe cannot separately price the instructions used for panic
handling, register saves, stack position or pointer checks.

Following the [slice placement study](../../puts/placement),
[link.py](link.py) intercepts the diagnostic library link. It places
both entries 64 bytes apart and the writer in a separate fixed region
using the same objects for all four links per ABI. The two offsets
modulo 64 independently take values 0 and 32, the positions seen on
the normal links. Moving an entry leaves the writer in place and vice
versa. The script restores the sources and requires a byte-identical
normal rebuild. No probe or linker script is used by a release.

| Diagnostic at 0/0 | C call | Direct | Generated | Shared GOT slot | Writer |
|---|---:|---:|---:|---:|---:|
| 0.5.1 | 10aa | 5080 | 50c0 | 55bf0 | 52c0 |
| develop | 10aa | 14080 | 140c0 | d9278 | 142c0 |

The diagnostic callers compile the same C file with function sections
and put the loop at 10a0. Only the direct version renames the shared
write at preprocessing. The linked loop instructions match apart from
the call displacement. The generated and direct entries have different
absolute addresses, and GOT slots and surrounding code can differ
between builds. Relinking can change other costs. Use the normal links
for the release comparison.

## Reading the evidence

[compare_calls.py](compare_calls.py) uses the [existing paired rule](../recovery#method).
Each series starts with 16 rounds. The eight slots are shuffled within
each round with seed 989, then the 16-row slice and weighted batch
controls run with both labels. The latter uses the existing
[weighted callback](../../../storage/callbacks/dispatch.c). The probe
follows with 16 rounds of the shared null write. It visits the four
offset pairs in order (0/0, 0/32, 32/0, 32/32), each with legacy
generated, legacy direct, develop generated and develop direct, then
reverses the entire list. Odd rounds start in reverse order. Restricting
to any reported pair gives eight ABBA and eight BAAB rounds. Comparisons
sharing observations are correlated. Every launch uses a fresh process
and a nominal 100 ms batch after warmup and calibration.

In the [tables](tables.md), B is the first build named in “B vs A”.
Positive means slower. A and B show median wall ns per call across
launches. Each round uses the mean of two launches per side, then
100 × (B/A − 1). We report the median and inclusive quartiles, medians
by launch order and the corresponding thread CPU change. Noise is
the inclusive p90 of 32 absolute within-side repeat percentages.
Off CPU is the p90 share of wall time outside the thread. A change must
exceed noise and agree in at least 14 rounds in each quiet series,
with the same direction in both. Missing this rule leaves uncertainty.

## Timing windows and checks

**Only series 4 and 5 decide the comparison.** All series used CPU 3
on a shared i7-7700K. CPU 7 is its SMT sibling.
The [full tables](tables.md) give UTC windows and activity from cumulative
CPU ticks, excluding idle and I/O wait. Each host.csv records load, ticks
and counts of Java and build processes about every two seconds between
launches. Interference can start between samples.

* Series 1 had no sampled builds, but sibling activity rose to roughly
  50% near the end of the probe. The public null write took 4.87% longer
  in the median with 16 agreeing rounds and 8.42% repeat noise.
* In series 2 the sibling was 26.56% busy across public calls and 52.88%
  across the probe. Builds and Java overlapped. Sampling paused between
  launches from 12:37:28 to 12:40:32 UTC to give Java priority.
* In series 3 the sibling was 70.28% busy during the public comparison.
  New launches paused several times for builds and other activity.
  The next attempt stopped after recording 28 launches. The
  [partial data](results/interrupted) are outside the complete schedules.

These runs are excluded in full. For the repeats,
[quiet.py](quiet.py) checks for Java, Cargo, rustc, cc1, cc1plus and ld
before each timed launch. It waits two seconds and checks again if any
are present or if CPU 7 was over 25% busy since the preceding launch
started or the last wait began. It never interrupts a child, drops
a sample or changes the schedule. Delays can separate paired launches.
The [activity calculation](activity.py) uses the start and end ticks
of every launch including calibration. This separates time spent
waiting between launches from activity during the measurements.

| Series | Phase | CPU 7 during launches | CPU 7 including waits | Two-second waits |
|---|---|---:|---:|---:|
| 4 | Public | 1.86% | 2.02% | 4 |
| 4 | Diagnostic | 3.29% | 4.38% | 10 |
| 5 | Public | 1.49% | 1.63% | 2 |
| 5 | Diagnostic | 3.89% | 4.73% | 6 |

No monitored Java or build process appeared at either endpoint of any
of these 2,560 launches. See the [first](results/activity-4.csv) and
[second](results/activity-5.csv) activity logs. The zero-based launch
index follows samples.csv in each series. The first 768 launches use
normal links. The other 512 are diagnostic.

## Ownership and regression checks

All six generated Rust files and headers matched develop. All 191 enabled release
tests and the separately selected header check passed. The
optimized C smoke and standalone storage clients passed with absent,
empty and nonempty text. Both slot clients passed C ASan and UBSan
with leak detection against uninstrumented release Rust. Separate
Valgrind runs each reported 1,269 allocations, 1,269 frees, 36,868
bytes and zero errors.

Every complete series has two count processes per case and side.
After 100 warmups each process measures 1,000 calls. Shared and
updating writes each used one block of 40 bytes without a label and
three blocks totalling 78 bytes with text. Both getters used zero or
two blocks (38 bytes). The 16-row write used one block of 640 bytes
or 33 blocks totalling 1,232 bytes. Weighted dispatch used none.
Frees balanced and no reallocations occurred. Shared Rust and JNI
code are unchanged.

## Reproduce

From the repository root with both pins in Git, replay the
[raw launches, counts, host samples and hashes](results) and the
previous comparison.

```sh
d=examples/bench-c-collections/shipped/slots/forwarding
python3 -B "$d/compare_calls.py" | diff -u "$d/tables.md" -
python3 -B "$d/offsets.py" | diff -u "$d/offsets.md" -
python3 -B "$d/activity.py"
(cd "$d" && sha256sum -c activity.sha256)
python3 -B "$d/../recovery/recover.py" | diff -u "$d/../recovery/tables.md" -
```

Use Bash for the commands below. For fresh measurements use x86-64 glibc Linux, Rust and Cargo 1.93.1,
GCC 15.2, GNU ld.bfd 2.46, Valgrind 3.26 and Python 3. Paths can
affect binary hashes. The placement checks rely on these specific
symbols, sizes and offsets. The [build record](results/provenance.json)
includes locked Cargo commands and profiles. Both library and generator
use release opt-level 3. C uses `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`
and each side's generated header, with `-DLEGACY` on 0.5.1. Omit
`--offline` to fetch any missing dependencies.

```sh
out=$(mktemp -d)
export CARGO_BUILD_JOBS=4
python3 -B "$d/compare_calls.py" --build "$out" --offline
(
    set -eu
    cd "$out/callbacks/develop/source"
    c=examples/perftest-c
    generated=(target/release/build/perftest-c-*/out/labelled.h)
    for file in "$c"/generated/*; do
        cmp "$file" "${generated[0]%/*}/${file##*/}"
    done
    for name in smoke labelled_storage; do
        flags=()
        if [[ $name == labelled_storage ]]; then flags=(-DNDEBUG); fi
        cc -std=gnu11 -Wall -Wextra -Werror -O3 "${flags[@]}" "$c/c/$name.c" \
            -I"$c/generated" -L"$out/develop" -lperftest_c -Wl,-rpath,'$ORIGIN' -lm -o "$out/develop/$name"
        "$out/develop/$name"
    done
    tests=(cargo test --locked --offline --release --config profile.release.build-override.opt-level=3
           --tests -p perftest-c -p perftest-flat -p prebindgen-c)
    "${tests[@]}"
    "${tests[@]}" -- --ignored naming_policy_headers_compile
)
lscpu -e=CPU,CORE,ONLINE
# Give JNI first use and check the core and its sibling before each window.
for n in 1 2; do
    python3 -B "$d/quiet.py" "$out" --cpu 3
    mv "$out/activity.csv" "$out/results/activity-$n.csv"
done
python3 -B "$d/activity.py" "$out"/results/activity-*.csv
python3 -B "$d/offsets.py" "$out/results"
for side in legacy develop; do
    objdump -d --disassemble=run "$out/$side/time"
    for entry in direct generated; do
        objdump -d --disassemble=run "$out/probe/$side/0-0/$entry"
    done
    for dir in "$out/$side" "$out/probe/$side"/*-*; do
        lib="$dir/libperftest_c.so"
        nm -SC "$lib" | grep -E 'storage_put_by_read|direct_read'
        objdump -dC --no-show-raw-insn "$lib" | grep -A115 -E '<(direct_read|.*storage_put_by_read)>:'
        readelf -rW "$lib" | grep RELATIVE
    done
done
```

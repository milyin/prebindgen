# Inlining the Rust writer for a 16-row C loan

C callers replacing 16 unlabelled rows saw a repeatable gain with
one ordinary Rust inline hint. On the first 106-byte heap run,
`storage_put_slice(s, batch, n)` took 48.67 ns on 0.5.1.
`labelled_storage_put_slice(s, (labelled_payload_slice_view){batch, n})`
took 51.55 ns on develop and 44.19 ns with the hint. The caller still
owns the input and storage still makes an independent copy.

**Keep the shared writer unchanged.** The compiler removed the C
forwarding call on both builds, but the [conditional single-row
read](reads.md) regressed on the 106-byte build. Unlabelled reads
took 2.97 ns before and 3.31 ns with the hint in the first quiet
series. All 32 quiet rounds were slower. This fails the
[no new repeatable loss condition](https://github.com/milyin/prebindgen/issues/1228).

The [fresh-vector experiment](fresh/README.md) keeps the call and
tests an explicit clone loop without a hint. It replaces the duplicate
end test with a capacity check and increases work for null labels.

The [label-first experiment](first/README.md) reduces the work in
the clone loop even after counting both iterator helpers. Recovery
against 0.5.1 remains unresolved on the 106-byte control.

The [cold panic cleanup trial](cold/README.md) removes four instructions
from the successful C entry on a later develop pin. The unlabelled
106-byte control still loses to 0.5.1, and the heap result is inconclusive.

The [label-first Clone trial](clone/README.md) keeps the ordinary
slice writer. Unlabelled writes beat both baselines on both callers
at 106 and 119 bytes. Text results remain inconclusive, and changing
the shared Clone would also affect reads and JNI.

## Results

Paired changes for unlabelled writes, in percent, in the two quiet
series. Positive means slower on the right. **Bold** means both
series cleared the paired rule. See [all attempts](tables.md)
for times, noise, order splits and both label cases.

| Source bytes | Caller | Legacy → develop | Develop → hint | Legacy → hint |
|---:|---|---:|---:|---:|
| 106 | Heap | +5.78 / +5.33 | **−14.86 / −14.76** | **−9.98 / −9.89** |
| 106 | Control | **+7.42 / +7.05** | **−15.15 / −15.43** | **−9.39 / −9.42** |
| 119 | Heap | **−15.41 / −16.86** | −8.63 / −6.46 | **−22.31 / −21.97** |
| 119 | Control | **−16.98 / −16.85** | −4.61 / −5.99 | **−21.22 / −21.85** |

**The earlier loss reproduced.** The 106-byte control lost in both
series on unchanged develop. The heap caller lost in 28 of 32 rounds
and cleared only in the second series. The
[independent review](https://github.com/milyin/prebindgen/issues/1043#issuecomment-8162418427)
found a loss in 44 of 48 rounds, with +9.84%, +8.98% and +10.08%
and series 1 and 3 clearing. The [in-place control](../../README.md#results)
lost 6.87% and 7.47%. These results stand.

**The hinted build gained on both baselines at 106 bytes.** Each
caller beat unchanged develop in all 32 rounds. Both orders and
thread time agree. The gain against legacy survives even where the
two null branch targets match legacy modulo 64. The instruction
changes below give evidence beyond a relocated writer, though
other parts of the link still differ.

**At 119 bytes both modern builds beat legacy.** The additional
change from the hint was inside repeat noise in all four series.
All text comparisons were unresolved. Only the second 119-byte
control series cleared for text against legacy with the hint
(−3.29% against 2.71% noise). No candidate write showed a
repeatable loss.

## What the linked libraries do

[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
is **legacy**. **Develop** is
[the integrated heap study](https://github.com/milyin/prebindgen/commit/9e5896d2f19e621cab58a7b133bde1f42ae3762f).
**Hint** is the same tree with one line inserted between
`#[prebindgen]` and `pub fn labelled_storage_put_slice` in
[`labelled_storage.rs`](../../../../../../../perftest-flat/src/labelled_storage.rs).
The [builder](builds.py) adds `#[inline]` in a temporary Git index,
checks the diff and archives tree `f9683a6b3cdfff94a23002a310a7a683ed057fae`.
The two getter hints, generated loan and panic boundary, `to_vec()`
and assignment dropping the previous batch are unchanged.

The [106-byte develop entry](results/106/develop.txt) saves three
registers and calls through a GOT slot at +0x18. The entry and writer
occupy 315 and 604 bytes including cold paths. With the hint,
[one 931-byte entry](results/106/hint.txt) saves six registers and
contains both loops. The separate writer symbol and forwarding call
are gone. The combined symbol costs 12 more bytes. Across the library
`.text` shrinks by 128 bytes. Both observations repeat at
[119 bytes](results/119/links.json). Sizes exclude inter-symbol
padding for individual functions.

For the null case the table follows the backward branches taken
when the new row lacks a label and when the previous row has no
label to free. Addresses are hexadecimal with offsets modulo 64
in parentheses. The first column counts bytes in the absolute
source name. The body starts at the writer or the combined entry.

| Bytes | Build | Body | Clone branch target | Cleanup branch target |
|---:|---|---|---|---|
| 106 | [Legacy](results/106/legacy.txt) | 14b10 (16) | 14b80 (0) | 14cb0 (48) |
| 106 | [Develop](results/106/develop.txt) | 8a730 (48) | 8a7a0 (32) | 8a8d0 (16) |
| 106 | [Hint](results/106/hint.txt) | 746b0 (48) | 74740 (0) | 74870 (48) |
| 119 | [Legacy](results/119/legacy.txt) | 14b20 (32) | 14b90 (16) | 14cc0 (0) |
| 119 | [Develop](results/119/develop.txt) | 8a780 (0) | 8a7f0 (48) | 8a920 (32) |
| 119 | [Hint](results/119/hint.txt) | 74700 (0) | 74790 (16) | 748c0 (0) |

The two null branch targets move from +0x70 and +0x1a0 to
+0x90 and +0x1c0. The clone loop compares against a stack slot at
+0xcb where develop uses registers at +0xaf. Both paths still call
the allocation shim and allocate the 640-byte vector (+0x46 → +0x5e).
Text also allocates the box (+0xf6 → +0x110) and calls String clone
(+0x110 → +0x12a). The old text buffer and box are freed via R13,
and the old array via the slot at +0x1e1 → +0x201. Panic cleanup
remains in the traces.

Both hinted loops land at the **same offsets as legacy** on each
build. Their positions differ from unchanged develop even though
the body starts match modulo 64. Other code moved too. For example
the single getter grew from 510 to 529 bytes. The vector getter and
take moved without resizing. The [106-byte record](results/106/links.json)
and [119-byte record](results/119/links.json) include their addresses,
caller loops and hashes. As in the
[JNI hint controls](../../../../../../../bench-jni-storage/getters/isolation/hints/README.md),
actual inlining is observable but timings alone cannot isolate the
cost of one removed call from other changes in the link.

## Callers and checks

Both [callers](../README.md#what-the-two-callers-measure) use the
same three libraries at each length. The original heap array has
14-byte text and restores the original first replacement after
calibration. The control embeds the array, uses 13-byte text and
replaces like with like. Both reuse the same input in each timed
loop. The heap loop passes all three arguments from registers.
The control reloads the handle and length. Within each caller the
develop and hint timing executables are byte-identical. Every
launch verifies the loaded library with `dladdr` and file identity.

[Preparation](sample.py) checks the generated header and Rust
against their Git snapshots. Separate optimized and ASan/UBSan C
clients with leak detection exercise the release libraries. The
[heap checks](../heap.c) reuse inputs, release them before taking
two independent ordered snapshots, replace text with null, clear
and verify saved data after storage destruction. The
[additional checks](../../collect.py) cover mixed labels including
empty text, empty loans with live and null pointers and balanced
cleanup. The modern [mixed client](../../../../placement/mixed.c)
includes embedded NUL. The driver also verifies reads and take.
The callback clients run separately from write timing.

Each counter process performs 1,000 steady-state calls after seeding.
Empty, null and text use 0, 1 and 33 allocations respectively with
matching frees and zero reallocations. The array requests 640 bytes.
Each label adds a 24-byte owner and its buffer, giving 1,248 bytes
on the heap caller or 1,232 on the control. Heap input creation
and release are checked separately.

## Other operations

The [Kotlin runs](jni/README.md) used the same Rust input.
Checked JNI passed. The compiler kept the 604-byte writer in the
JNI library, changing an indirect call into a direct one. Neither
isolated slice replacement nor any mixed case showed a repeatable
loss against unchanged develop. All 12 mixed cases beat 0.5.1 in
both windows, as did isolated text replacement. The isolated null
comparison with 0.5.1 gained over all nine batches and remained
unresolved over batches 3–9.

On both modern links at both lengths the [control checks](controls.py)
ran the [storage driver](../../../../../driver.c), [weighted subscriber](../../../../../../storage/callbacks/dispatch.c)
and [ID-only subscriber](../../../../../ids/ids.c) under optimization
and ASan/UBSan with leak detection. The [106](checks/106/counts.csv)
and [119](checks/119/counts.csv) counters matched across builds and
repeats. All 112 rows balanced and no reallocations occurred.
Take used 1 or 3 allocations, a single read 0 or 2 and a vector
read 1 or 33, for null or text respectively. Item and batch
dispatch allocated nothing for either subscriber.

The first [14-case series](checks/106/pilot) on the 106-byte links
had 23.93% sibling activity. We excluded it in full. Single reads
without text took longer in 13 of 16 rounds and the linked getter
changed size. We selected that case after seeing the results and
ran it separately on the same frozen clients. No timing conclusion
about take, vector reads or callbacks follows from the excluded
series.

**Unlabelled single reads lost on the 106-byte build.** The two
quiet windows (3 and 7) gave +10.81% and +11.29% against repeat
p90 of 7.58% and 5.10%. Both orders and thread time agree. The
first went from 2.97 to 3.31 ns, the second from 2.93 to 3.26 ns.
Each had 16 of 16 positive rounds. This is a whole-call regression
against unchanged develop. The comparison with 0.5.1 from earlier
read studies is separate.

**At 119 bytes the read result remains unresolved.** Windows 2 and
4 gave +10.79% and +10.65% with 15 and 14 positive rounds, below
repeat noise of 31.62% and 28.23%. The [read tables](reads.md)
retain all 704 focused launches and 896 pilot launches. The same
10% sibling cutoff excluded five focused series at 106 bytes and
two at 119 bytes. The paired rule below applies separately at each
length. We stopped after checking the read risk because the
106-byte loss rules out the shared change.

The [single-row driver](../../../../../driver.c#L141-L149) seeds
one row with ID 7, reads it with `labelled_storage_get(s, &p)`,
adds the ID and drops only when a label is present. This is the
conditional cleanup case from the [read study](../../../../../reads/README.md).
The full migration loop calls the destructor even for null.
The [successful null path](checks/get.txt) has no calls. Develop
holds the flag in R14B. With the writer hint it saves the flag to
the stack at +0x2c and reloads at +0xa5. The frame grows from 72
to 88 bytes. Register use and instruction positions change together.
We cannot attribute timing to one stack access.

The [ID 55 comparison](singles/README.md) measures both cleanup
policies against 0.5.1, unchanged develop and the diagnostic hint
on fresh builds at both lengths. It keeps the ID 7 result separate.

## Timing protocol

The [existing sampler](../../../study.py) uses the three sides in
legacy, develop, hint order and then in reverse, switching the
starting order every round. This gives ABBA then BAAB for each
pair, as in the [three-build comparison](../../../../../slots/recovery/recover.py).
The three comparisons share launches. Each 16-round series shuffles
null and text with seed 989 and uses `3 16 0 100` and `3 16 1 100`.
After 100 warmups each process doubles calls until reaching 50 ms
and times twice that count. The 100 ms target is nominal.

The [tables](tables.md) show each side's median ns across 32 launches
and the median percentage change in the ratio of per-round means,
with quartiles, splits by order and the corresponding thread result.
Positive means slower on the right. The [paired rule](../../../../../README.md#timing-protocol)
requires at least 14 of 16 rounds agreeing in sign and a magnitude
above the inclusive p90 of 32 within-side absolute percentage changes
from first to second launch. Both quiet series must clear in the
same direction. Off-CPU p90 uses 100 × (1 − thread / wall).

The shared i7-7700K ran all 1,536 launches on CPU 3 sequentially.
Each series waited until that CPU and sibling CPU 7 were below 10%
busy over five seconds. The [heap cutoff](../quiet.py) excludes whole
series at or above 10% sibling activity. All eight attempts qualified
(1.31–4.60%). Raw CSVs retain wall and thread nanoseconds, calls,
checksums, order and host counters before each six-launch group
and at the end. Frozen hashes are checked around each series.
All 144 counter rows are included. Short bursts remain possible.

## Reproduce

From this directory with Python 3 and both commits available,
verify inputs, links, raw hashes, counts, order, host activity and
tables. The last commands replay the two preceding comparisons and
the independent review.

```sh
set -eo pipefail
python3 -B audit_inline.py | diff -u tables.md -
python3 -B reads.py | diff -u reads.md -
bash jni/tables.sh | diff -u jni/tables.md -
python3 -B ../audit_heap.py | diff -u ../tables.md -
python3 -B ../../audit.py | diff -u ../../tables.md -
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B ../../../replay.py --review
```

For fresh timings follow the [in-place setup](../../README.md#reproduce)
through the cache population step. Return here with an empty run
destination, an 86-byte absolute `ROOT` and 92-byte cache name.
Use upstream Rust/Cargo 1.93.1 and LLD 21.1.8 on x86-64 Linux.
The measured host used GCC 15.2, binutils 2.46, glibc 2.43 and
Python 3.14.9. Choose a quiet SMT core. The first build command
creates the hint and unchanged develop links. Inspect the entries
before continuing. If the writer call remains and only placement
changes, stop there.

```sh
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
python3 -B builds.py "$ROOT/run"
for n in 106 119; do
    for side in develop hint; do
        lib="$ROOT/run/$n/$side/libperftest_c.so"
        nm -SC "$lib" | grep labelled_storage_put_slice
        objdump -dw --disassemble=labelled_storage_put_slice "$lib"
    done
done
python3 -B builds.py "$ROOT/run" legacy
python3 -B sample.py prepare "$ROOT/run"
python3 -B sample.py sample "$ROOT/run" --cpu 3
python3 -B audit_inline.py "$ROOT/run/results"
python3 -B controls.py prepare "$ROOT/run"
python3 -B reads.py --inspect "$ROOT/run"
python3 -B reads.py --sample "$ROOT/run" --cpu 3
python3 -B reads.py --audit "$ROOT/run"
```

Each side starts with a fresh archive at the same name per length.
The [release builder](../../../../../../storage/callbacks/compare.py)
uses the legacy and [adjusted develop](../../../../../measure.py) locks
and `--release --locked --offline --config profile.release.build-override.opt-level=3`.
Both profiles report opt-level 3. Both C callers use
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror` with `-DLEGACY` on
0.5.1 and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Counters add `-DCOUNT` and `counter.c`. Sanitized clients add
`-fsanitize=address,undefined -fno-omit-frame-pointer`.
Check actual hashes and addresses on rebuild. The disassembly and
replay checks expect this toolchain's x86-64 loop and symbol shapes.

The [focused runner](reads.py) stores each length's series log
and CSVs under `reads/checks/LENGTH` in the run directory. Its
`--audit` mode replays that fresh comparison. The default replay
also includes the archived pilot. The optional
`python3 -B controls.py sample "$ROOT/run" --cpu 3` runs the entire
grid. Only its first series was collected here.

For the additional Rust checks, extract the candidate tree with
`git archive` after building, copy the adjusted develop lock to
`Cargo.lock` and run the following in that archive. The first
command passed 560 tests. The C11/C++11 header test passed
separately. All six C headers and Rust outputs matched.

```sh
cargo test --release --locked --offline --tests -p perftest-c -p perftest-flat -p prebindgen-c -p prebindgen-jni
cargo test --release --locked --offline -p prebindgen-c --lib -- --ignored --exact naming::tests::naming_policy_headers_compile
for file in examples/perftest-c/generated/*; do
    cmp "$file" target/release/build/perftest-c-*/out/"${file##*/}"
done
```

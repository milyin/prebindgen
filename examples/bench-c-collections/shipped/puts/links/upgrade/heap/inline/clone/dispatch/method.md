# Reproduce the transfer and subscriber measurements

Run here with Bash, Python 3.11 or newer with assertions, and Git
history containing both pins. Replay uses a temporary Git index to
recreate the trial tree. It needs neither a compiler nor a quiet CPU.

```sh
set -eo pipefail
python3 -B replay_dispatch.py | diff -u tables.md -
python3 -B -m unittest -q test_dispatch
s=../../../../../../..
python3 -B "$s/take/transfers.py" | sed -n '/^## Series 1/,$p' | diff -u "$s/take/tables.md" -
python3 -B "$s/batches/replay.py" | diff -u "$s/batches/tables.md" -
(cd ../inline-c && python3 -B replay_c.py | diff -u tables.md - && python3 -B -m unittest -q test_c)
```

## Build the six ordinary releases

Use the [matched builder](../inline-c/method.md#source-and-build) on
x86-64 Linux. Set `ROOT` to an empty absolute scratch directory whose
name is 86 bytes long. Use upstream Rust 1.93.1 (`01f6ddf75`),
Cargo 1.93.1 (`083ac5135`), Rust LLD 21.1.8, GCC 15.2, GNU binutils
and glibc. Each length's [manifest](archive/106/links.json) records
the exact versions, commands, profiles and hashes.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
# Populate an empty registry cache first if needed.
# python3 -B ../../integrated/check_lock.py --fetch
python3 -B ../../integrated/check_lock.py
python3 -B ../inline-c/build_c.py "$ROOT/run"
git diff e8eb363dbeeb89c628245961915b66d32c1f45b2 47276e60cb811d0556a6f8c14446cb30e0584823
python3 -B collect_dispatch.py prepare "$ROOT/run"
python3 -B replay_dispatch.py "$ROOT/run/archive" --links-only
```

| Side | Git commit or tree | Lock SHA-256 |
|---|---|---|
| legacy | `5e149f869710dfb71162c5af854c20e3ccb44cef` | `05778511f09704a15aff3e77af3bee3dd371fffdc96bbcf0885e3da54e783b2e` |
| develop | `e8eb363dbeeb89c628245961915b66d32c1f45b2` | `a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6` |
| trial | `47276e60cb811d0556a6f8c14446cb30e0584823` | same as develop |

The trial replaces the derived clone with the explicit label-first
clone and adds `#[inline]`. Each fresh archive at a given length uses
the same absolute source name and 92-byte cache name. Cargo runs
`build --release --locked -p perftest-c --config profile.release.build-override.opt-level=3 --message-format=json-render-diagnostics --offline`.
Both the generator and library must be optimized. The builder checks
generated C and Rust against Git. The [probe](../inline-c/layout.c)
checks size 40, alignment 8 and field offsets 0, 8, 16, 24 and 32.

## Check the exact libraries and clients

[Preparation](collect_dispatch.py) links each client with
`cc -std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`, adding `-DLEGACY`
for 0.5.1 and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
All three client directories point to the same header, Rust binding
and library for each build. The builder's top-level `time` and `count`
hashes must match the weighted client's. The other executables are
under their caller names.

Every launch reports its library via `dladdr`. The two batch clients
query the item entry, so a separate optimized run with
`LC_ALL=C LD_DEBUG=bindings` also verifies the exact batch symbol.
For each caller the resolved file must match the reported file and the
frozen release. The manifests include the loaded hash, C call sites,
caller disassembly, and C and Rust locations. The [release
inspector](../release/linked.py) resolves calls and normalizes address
displacements. Replay compares the four sizes, shapes and selected
calls with [the earlier listings](../release/entries.txt). Rebuilds can
change file hashes and addresses even at the same name length.

- [take.c](../../../../../../../take/take.c) uses operation 1. The
  legacy caller keeps its scalars and recreates an optional label.
  Both modern callers write every field. The no-argument checks mix
  null, empty and nonempty replacements, verify the consumed slot and
  read each snapshot again after storage destruction. The counter
  checks exact frees at replacement, destruction and individual drops.
  Each timed process checks the last row after destroying storage.
  Its CSV sum field is a zero placeholder.
- [ids.c](../../../../../../../ids/ids.c) uses operation 6. A separate
  handler checks all fields, label lengths, one call per dispatch and
  one context drop. The measured handler only adds IDs 0 through 15.
- [dispatch.c](../../../../../../../../storage/callbacks/dispatch.c)
  uses operation 6. It counts deliveries and updates the context sum
  once per row. The [extra check](check_weighted.c) calls this same
  handler four times and checks each delivery separately. Both
  subscribers release the source rows before dispatch and retain only
  scalar observations from the borrowed slice.

Run optimized, counting and sanitized executables without arguments.
Sanitized clients add `-fsanitize=address,undefined -fno-omit-frame-pointer`
with `ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`.
Rust stays release-built. Separate `-DCOUNT` clients use the
[glibc counter](../../../../../../../../storage/counter.c) or the
[ASan hooks](../inline-c/write_count.c) after 100 warmups over 1,000
calls. The hooks check balanced requested and freed bytes in steady
state. Only the glibc counter measures reallocations. Both subscribers
first allocate and drop a labelled probe to check interception.
The `counts` arrays are null then text, with allocations, reallocations,
requested bytes and frees per call. Each timing attempt repeats the
optimized counts twice in fresh processes before measurement.

## Timing and decisions

Give JNI first use of timing resources. Wait for other timing runs to
finish. Select a quiet SMT core and keep the same CPU throughout.
Sampling resumes after complete attempts. Preserve the entire archive.

```sh
set -eo pipefail
python3 -B collect_dispatch.py sample "$ROOT/run" --cpu 3
python3 -B replay_dispatch.py "$ROOT/run/archive"
```

The [paired sampler](../../../../../../../slots/recovery/recover.py)
runs `1 1 L 100` for repeated transfers and `6 16 L 100` for each
subscriber. L is 0 for null or 1 for text. For each caller it alternates
106 and 119 bytes between qualifying series. Both logical CPUs must
be below 10% busy over five seconds before launching. The sibling
must stay below 10% busy averaged over the attempt. Idle includes
I/O wait. Exclude the whole attempt otherwise. Stop at two qualifying
attempts per caller and length.

Each numbered folder holds the successful quiet check in `before.json`,
allocation counts and all raw launches. Each caller's `provenance.json`
records UTC times, load, CPU ticks, frozen artifacts and CSV hashes.
The sampler checks artifact hashes before and after each attempt.
It shuffles label order with seed 989 in 16 rounds. Even rounds run
legacy, develop, trial, trial, develop, legacy. Odd rounds reverse the
first three sides and mirror them. Both direct pairs therefore share
the trial observations with eight ABBA and eight BAAB rounds. After
100 warmups each process doubles calls until at least 50 ms, then
times twice as many. The 100 ms target is nominal.

The [tables](tables.md) show median wall ns per call over 32 launches
per build. Within each round compare mean ns per call using
100 × (trial / baseline − 1). Report the median of those 16 changes,
inclusive quartiles, order splits and the analogous thread CPU
change. Off-CPU p90 uses 100 × (1 − thread / wall). Repeat p90 is the
inclusive 90th percentile of 32 within-build differences per pair,
100 × |second / first − 1|. A direction needs 14 or more agreeing
signs and an absolute median strictly above repeat p90 in each of
the two qualifying attempts, with matching direction before rounding.
A quiet sibling average can still hide short bursts.

## Incomplete attempt

The [119-byte ID fragment](archive/119/ids-interrupted) falls between
complete attempts 1 and 2. The sampler reached round 5 counting from
zero. Its progress lines mark the start of each case. The counts
file closed before timing, but the samples file was still empty and
the host window was never committed. Replay checks the counts and
schedule prefix and excludes the fragment entirely. After setting
aside that directory, the same sample command restarted the full
16 rounds with the next complete attempt number. No results were
combined across the interruption.

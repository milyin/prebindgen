# Reproduce the integrated slice comparison

Run here with Bash, Python 3.11 or newer, and Git history for both pins.
The replay uses the archived listings and samples. No Rust build or timing
host is needed. The later commands check the preceding studies with their
original locks and inputs.

```sh
set -eo pipefail
python3 -B audit_integrated.py | diff -u tables.md -
python3 -B -m unittest -q test_integrated
python3 -B ../extend/audit_extend.py | diff -u ../extend/tables.md -
python3 -B ../first/audit_first.py | diff -u ../first/tables.md -
python3 -B ../fresh/audit_fresh.py | diff -u ../fresh/counts.md -
python3 -B ../audit_inline.py | diff -u ../tables.md -
python3 -B ../../audit_heap.py | diff -u ../../tables.md -
python3 -B ../../../audit.py | diff -u ../../../tables.md -
python3 -B ../../../../replay.py | diff -u ../../../../tables.md -
gh api repos/milyin/prebindgen/issues/comments/8162418427 --jq .body | python3 -B ../../../../replay.py --review
```

## Resolve and build

Use upstream x86-64 Linux Rust 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`) and Rust LLD 21.1.8. The C builds used GCC 15.2,
binutils 2.46 and glibc 2.43. Python was 3.14.9. Choose an empty
absolute scratch directory with an 86-byte name for `ROOT`. The two
builds at each length share a source name, a 92-byte Cargo cache name
and three jobs. The builder pads the source name to 106 or 119 bytes.
It extracts each pin from Git and removes the source and build tree
between releases. No linker scripts or writer edits are applied.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
python3 -B integrated.py lock | sha256sum
# Omit this step with a populated registry cache.
python3 -B check_lock.py --fetch
python3 -B check_lock.py
python3 -B integrated.py build "$ROOT/run"
python3 -B integrated.py prepare "$ROOT/run"
python3 -B audit_integrated.py --links-only "$ROOT/run/results"
```

The [historical helper](../../../../../../measure.py) produces
`c659a8f6549fa093d6a5db5ff4508ca0d25c3d2f7693c473c2e5d5e0c116d068`.
On [the encoding merge](https://github.com/milyin/prebindgen/commit/b05a6753b4a787db0ca97c223be0ae707322d041)
the locked offline release build exited 101 with that lock.
[The new helper](integrated.py) requires exactly that input and adds
`"syn 2.0.119"` only to the dependency list of `perftest-kotlin`.
Both syn versions were already pinned. The helper checks all parsed
fields including versions and checksums, and requires output SHA-256
`a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6`.
The historical helper and 0.5.1 lock remain unchanged.

[The Cargo check](check_lock.py) independently permits offline resolution
on a disposable copy of the old lock at the encoding merge. It requires
byte equality with the new lock. It runs `cargo tree --locked --offline -p perftest-c`
in four clean archives. Substituting `SOURCE` for the checkout name and
stripping outside whitespace gives the same 128-line tree at
[the preceding measurement](https://github.com/milyin/prebindgen/commit/0752535cc3b7aa77285a70e9485dc65b69980c69),
[the reply merge](https://github.com/milyin/prebindgen/commit/9e2c07b1aff08ff1f0cf4d06668eef1ab8793e2c)
and the encoding merge. Its SHA-256 was
`bfeb5c6f5ca6949d9e02ad012df0ed39ad6fbddc85aaac72eb6a964e2e0b66af`.
The 143-line legacy tree is checked separately.

The [ordinary builder](../builds.py) invokes
`cargo build --release --locked --offline -p perftest-c --config profile.release.build-override.opt-level=3`
with JSON diagnostics. Library and generator profiles must both show
opt-level 3. It checks the generated header and Rust bindings against
the corresponding commit. The replay compares the calls, entries and
writers to the [earlier release links](../extend/results), including
the resolved target of the forwarding call. It uses the
[existing panic reference check](../singles/replay_singles.py) to verify
the displacement and target annotation of a relocated message load.
Inspect a failed comparison before measuring. Other builds can produce
different addresses even at the same source length.

The absolute filename of [heap.c](../../heap.c) can vary. With GCC
15.2, shortening it from 168 to 167 bytes moved assertion strings and
changed the executable's `.text` hash on both releases. The audit
compares the calibration and timed loops with the earlier links,
including instruction bytes, call sites and indirect slots. It checks
the control loop too. Within one run each release must still have the
same heap `.text` hash and identical client executables at 106 and 119
source bytes. The sampler freezes whole files before and after each
series. The [regression tests](test_integrated.py) use the observed
hashes for both filename lengths and reject changes to either heap
loop or the control.

## Check ownership and time the frozen builds

The C flags are `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` on 0.5.1 and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Separate counters add `-DCOUNT` and counter.c. Sanitized clients add
`-fsanitize=address,undefined -fno-omit-frame-pointer` and run with
`ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1` against
ordinary release Rust. Preparation runs these checks outside timing.

Use an available quiet SMT core after JNI checks. Each launch checks
the actual library with `dladdr` and file identity. The sampler checks
frozen hashes around each series. Rerunning the sample command resumes
after complete series. Retain the entire results directory.

```sh
python3 -B integrated.py sample "$ROOT/run" --cpu 3
python3 -B audit_integrated.py "$ROOT/run/results"
```

The [paired protocol](../README.md#timing-protocol) uses only legacy
and develop here. After 100 warmups each process doubles calls until
reaching 50 ms, then measures twice that count. The arguments are
`3 16 0 100` and `3 16 1 100`. Each series shuffles label order
with seed 989 over 16 rounds, alternating ABBA and BAAB. Both logical
CPUs must be below 10% busy over five seconds before launch. A sibling
at or above 10% over a series excludes the whole attempt. Sampling
stops after the second quiet series for each caller and length.

[Replay](audit_integrated.py) checks raw hashes, counts, order,
checksums, activity, exclusions and non-overlap. Times are medians
over 32 launches per side. The paired change is the median percentage
change of round means. Tables include inclusive quartiles, splits by
order, thread CPU change and p90 of 100 × (1 − thread / wall). Repeat
noise is the inclusive p90 of 32 absolute percentage changes from first
to second launch within a build. A direction requires at least 14 of
16 agreeing signs and magnitude strictly above repeat noise in **each**
quiet series with the same sign in both.

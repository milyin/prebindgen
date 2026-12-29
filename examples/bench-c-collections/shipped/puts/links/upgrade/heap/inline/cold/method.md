# Reproduce the cold panic cleanup trial

Run from this directory with Bash, Python 3.11 or newer and both release
commits in Git. For replay, the trial tree and the Rust toolchain are
unnecessary. The [audit](audit_cold.py) uses the archived disassembly,
caller records, boundary results, hashes and raw samples. It checks all
attempts before reporting the two quiet results for each pair.

```sh
set -eo pipefail
python3 -B audit_cold.py | diff -u tables.md -
python3 -B -m unittest -q test_cold
python3 -B ../integrated/audit_integrated.py | diff -u ../integrated/tables.md -
(cd ../integrated && python3 -B -m unittest -q test_integrated)
python3 -B ../extend/audit_extend.py | diff -u ../extend/tables.md -
```

## Build and check the two modern links first

Follow the [integrated toolchain and cache setup](../integrated/method.md#resolve-and-build).
Use upstream x86-64 Linux Rust 1.93.1 (`01f6ddf75`), Cargo 1.93.1
(`083ac5135`), Rust LLD 21.1.8, GCC 15.2 and binutils 2.46. Set
`ROOT` to an empty 86-byte absolute scratch directory. The cache name
must be 92 bytes. A populated registry cache can skip the fetch.
Builds use three jobs, the same source name for each side at each
length, and a fresh Git archive every time.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
python3 -B ../integrated/check_lock.py --fetch
python3 -B ../integrated/check_lock.py
python3 -B build_cold.py "$ROOT/run"
python3 -B paths.py "$ROOT/run"
python3 -B check_boundary.py "$ROOT/run"
```

The [builder](build_cold.py) starts at develop
`f9c3e0863f6aca8952c6dc5007cc7ad78956ecfa`. A temporary Git index
changes only the runtime's panic arm and adds one helper, producing
tree `66117701d4f7a9cce79c08a901d3a420e4999500`. After building,
inspect the exact diff with the command below.

```sh
git diff f9c3e0863f6aca8952c6dc5007cc7ad78956ecfa 66117701d4f7a9cce79c08a901d3a420e4999500
```

Both modern trees use the [checked lock](../integrated/integrated.py)
with SHA-256 `a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6`.
The legacy commit `5e149f869710dfb71162c5af854c20e3ccb44cef` uses
`05778511f09704a15aff3e77af3bee3dd371fffdc96bbcf0885e3da54e783b2e`.
The [ordinary builder](../builds.py) runs
`cargo build --release --locked --offline -p perftest-c --config profile.release.build-override.opt-level=3`
with JSON diagnostics. It checks both opt-levels and compares the
generated benchmark header and Rust bindings to Git. The direct loan
must still use the original pointer and length.

[Inspect the entries](paths.py) before timing. The x86-64 checks
require a single call to the resolved writer on success, the same
loan instructions and exactly the removal of the r15 and r14 saves
and restores. Stack usage includes pushes and local reservation
before the call. It excludes return addresses and the writer's frame.
The writer comparison keeps all 604 bytes except the four displacement
bytes of each RIP-relative reference or direct call. It checks the
corresponding target names at the same offsets. The [listing tool](../linked.py)
resolves indirect slots from ELF relocations. The successful path is
the straight line through the first return for a valid call with a live
storage pointer. These are static instruction counts.

[Check behavior](check_boundary.py) separately. It adds [one test](boundary.rs)
to disposable archives and runs
`cargo test --release --locked --offline -p prebindgen-runtime --test cold_boundary`.
The local guard drops during unwind. The payload drops once after the
catch and before return. The probe checks the exact generic message,
ordinary error text and buffer identity, success and recovery.
For each modern library it compiles [a C process](abort.c) against
the corresponding generated header and links the measured library
by absolute name. It verifies library identity, disables core files
and requires the fixture panic followed by the binding error and
SIGABRT. The fixture exercises a generated non-Result call through
the same boundary without violating the slice loan's preconditions.
Stop if either check fails.

For the additional runtime suite, use separate clean archives after
the builder creates the trial tree.

```sh
for pin in f9c3e0863f6aca8952c6dc5007cc7ad78956ecfa 66117701d4f7a9cce79c08a901d3a420e4999500; do
    src=$(mktemp -d "$ROOT/runtime.XXXXXXXX")
    git -C "$(git rev-parse --show-toplevel)" archive "$pin" | tar -x -C "$src"
    cp "$ROOT/run/develop.lock" "$src/Cargo.lock"
    (cd "$src" && cargo test --release --locked --offline -p prebindgen-runtime)
done
```

## Prepare and sample

```sh
python3 -B build_cold.py "$ROOT/run" legacy
python3 -B sample_cold.py prepare "$ROOT/run"
python3 -B audit_cold.py --links-only "$ROOT/run/results"
```

[Preparation](sample_cold.py) uses the
[integrated C flags and ownership checks](../integrated/method.md#check-ownership-and-time-the-frozen-builds).
Optimized and ASan/UBSan C clients with leak detection run against the
same release Rust libraries. The [caller comparison](../integrated/audit_integrated.py)
checks the calibration and timed heap loops and the control loop
including sites and slots. A different checkout name can move
assertion strings outside those loops. Executable and heap text hashes
must remain fixed within each ABI across the measured links.

Give JNI checks first use of timing resources. Choose a quiet SMT core.
On the measured host CPU 3 shares a core with CPU 7. Resume after
complete series with the same sample command. Keep every attempt.

```sh
python3 -B sample_cold.py sample "$ROOT/run" --cpu 3
python3 -B audit_cold.py "$ROOT/run/results"
```

The [three-way protocol](../README.md#timing-protocol) uses 16 rounds
with a nominal 100 ms target, seed 989 and both label cases in each
round. Legacy, develop, cold, cold, develop, legacy alternates with its
opposite starting order. Each pair projects to ABBA then BAAB.
Both logical CPUs must be below 10% busy over five seconds before
launch. A sibling at or above 10% busy excludes the whole attempt.
The sampler checks frozen files around every series. Each process
checks the loaded library by file identity. Counter processes run
separately before each series.

For each pair the tables show median ns per call across 32 launches
per build, the median percentage change in round means, inclusive
quartiles, both launch orders, thread CPU change, off-CPU p90 and
repeat p90. Repeat variation uses the absolute percentage change from
first to second launch within each side and round. A direction needs
at least 14 agreeing signs and magnitude strictly above the inclusive
p90 of those 32 repeats in **each** quiet series, with the same sign
in both. Decisions use unrounded values.

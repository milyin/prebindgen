# Replay the label-first Clone study

Run the commands here with Bash, Python 3.11 or newer, GNU objdump and
Git history for both releases. Replay uses the saved machine code, GDB
offsets and raw samples. The tree test writes disposable Git objects
using a temporary index. It leaves the checkout and branch unchanged.

```sh
set -eo pipefail
python3 -B audit_clone.py | diff -u tables.md -
python3 -B -m unittest -q test_clone
python3 -B ../integrated/audit_integrated.py | diff -u ../integrated/tables.md -
python3 -B ../extend/audit_extend.py | diff -u ../extend/tables.md -
```

## Build and trace before timing

The x86-64 Linux builds used upstream Rust 1.93.1 (`01f6ddf75`),
Cargo 1.93.1 (`083ac5135`), Rust LLD 21.1.8, GCC 15.2, binutils 2.46,
glibc 2.43 and Python-enabled GDB 17.1. Choose an absolute scratch
directory with an 86-byte name for `ROOT` and an unused `run` child.
Use the [integrated lock and cache procedure](../integrated/method.md#resolve-and-build).
The fetch command is only needed for a cold cache.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=3
# python3 -B ../integrated/check_lock.py --fetch
python3 -B ../integrated/check_lock.py
python3 -B build_clone.py "$ROOT/run"
git diff e8eb363dbeeb89c628245961915b66d32c1f45b2 31d67cdd7ad6a1f688828a972dca1b2c43eafe8a
python3 -B record_clone.py "$ROOT/run"
python3 -B audit_clone.py --paths-only "$ROOT/run/results"
```

[The builder](build_clone.py) creates the trial tree from
[develop](https://github.com/milyin/prebindgen/commit/e8eb363dbeeb89c628245961915b66d32c1f45b2).
It removes the derive on LabelledPayload and implements Clone in the
same module. It checks the only changed file and its exact bytes.
[The ordinary builder](../builds.py) extracts clean Git archives at
the same absolute name within each length. Source names are 106 and
119 bytes, the Cargo cache name is 92 bytes and each build has three
jobs. The integrated lock has SHA-256
`a9cd301bf8b75efdd961c97e8f5bb449f9e34ea5ea64d36dfbdb7f7bec6258f6`.
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef)
uses its historical lock. The command for each archive is
`cargo build --release --locked -p perftest-c --config profile.release.build-override.opt-level=3 --message-format=json-render-diagnostics --offline`.
Both profiles must show opt-level 3. The generated benchmark header
and Rust binding must match Git.

[The recorder](record_clone.py) checks loaded file identity and uses
[the existing GDB script](../first/steps.gdb) on the heap counter with
arguments `3 16 0 0` and `3 16 1 0`. It skips the first write. The
second replaces 16 live rows with 16 of the same kind. The trace starts
at the Rust writer and runs through its return. GDB enters direct helper
calls. Neither build needed any on this path.

[Replay](audit_clone.py) disassembles the saved bytes at their linked
addresses, follows executed edges, and checks 16 consecutive identical
copies followed by 16 consecutive identical old-row drops. The remaining
instructions are fixed work. As in the
[extension study](../extend/method.md#what-the-counts-include),
each call to the allocator shim, allocation, String clone or deallocation
counts once. Their internals are outside the writer totals. Replay checks
the entire sequence of indirect calls against the resolved targets,
including the deallocator loaded into a register. The C entry adds its
straight-line success path through the first return. Pushes, pops and
explicit stack memory operands count once each. Address calculations
and implicit return-address traffic are excluded. Static sizes count
the entire symbols including cold paths, independently of execution.

Stop if either unlabelled replacement fails to reduce total instructions.
The offsets and call checks describe these particular links. Investigate
any mismatch before using a rebuild.

## Check the six libraries and run both callers

```sh
set -eo pipefail
python3 -B ../builds.py "$ROOT/run" legacy
python3 -B time_clone.py prepare "$ROOT/run"
python3 -B audit_clone.py --links-only "$ROOT/run/results"
(cd ../first && python3 -B -c 'from check_clients import check, Path; import os; check(Path(os.environ["ROOT"])/"run","trial")')
python3 -B time_clone.py sample "$ROOT/run" --cpu 3
python3 -B audit_clone.py "$ROOT/run/results"
```

[Preparation](time_clone.py) checks the [heap](../../heap.c) and
[control](../../../../../../driver.c) callers, the mixed-label and
empty [ownership checks](../../../collect.py), and allocation counters
outside timing. Flags are `-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` on 0.5.1 and `-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Counters add `-DCOUNT` and counter.c. Sanitized C clients add
`-fsanitize=address,undefined -fno-omit-frame-pointer` and run with
`ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1`. The heap
and extended ownership clients also run with standalone
`-fsanitize=leak -fno-omit-frame-pointer`. Rust remains release-built.
Counters average 1,000 writes after 100 warmups. The [extra untimed
clients](../first/check_clients.py) compare both modern links on reads,
take and both subscribers.

The audit checks both baseline listings against the integrated study,
allowing its verified panic message relocation. It checks the control
and both heap loops including call sites and slots. Absolute C source
filenames can move assertion strings elsewhere. Whole executable and
library hashes are frozen within the study. Each measured process
identifies the loaded library via dladdr. [106](results/106/links.json)
and [119](results/119/links.json) record the pins, inputs, toolchain,
commands, hashes and positions.

Give JNI first use of timing resources. Use a quiet SMT core.
[The sampler](../sample.py) waits for both logical CPUs to be below
10% busy over five seconds before each series. It saves every attempt,
excluding the whole series if sibling activity reaches 10%. Rerunning
the sample command resumes after complete series. Keep the entire
results directory.

[The three-way protocol](../README.md#timing-protocol) uses 16 rounds
per series. Each round visits legacy, develop and trial then reverses,
alternating which end starts. Seed 989 shuffles the two label cases.
Each launch uses `3 16 0 100` or `3 16 1 100`, warms up for 100 calls,
doubles until reaching 50 ms and times twice that count. The 100 ms
target is nominal.

Tables give medians across 32 launches per build. Paired changes use
the median percentage change in round means. Replay reports inclusive
quartiles, ABBA and BAAB splits, thread CPU change, and p90 of
100 × (1 − thread / wall). Repeat noise is the inclusive p90 of 32
absolute percentage changes from first to second launch within a
build for that pair. A direction needs at least 14 agreeing signs and
magnitude strictly above noise in each of two quiet series, with the
same direction in both. The decision uses unrounded ratios.

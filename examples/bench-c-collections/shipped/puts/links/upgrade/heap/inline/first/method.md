# Reproduce the label-first trial

Run from this directory in Bash with Git history for both pins, Python 3
and GNU objdump. Replay needs no compiler or running process.

```sh
set -eo pipefail
python3 -B audit_first.py | diff -u tables.md -
python3 -B -m unittest -q test_trace
python3 -B ../fresh/audit_fresh.py | diff -u ../fresh/counts.md -
python3 -B ../audit_inline.py | diff -u ../tables.md -
python3 -B ../reads.py | diff -u ../reads.md -
python3 -B ../singles/replay_singles.py | diff -u ../singles/tables.md -
bash ../jni/tables.sh | diff -u ../jni/tables.md -
```

For fresh builds, follow the [cache instructions](../../../README.md#reproduce)
through the fetch step. Use an 86-byte absolute `ROOT` and 92-byte cache
path, upstream Rust/Cargo 1.93.1 on x86-64 Linux, LLD 21.1.8, GCC 15.2,
binutils 2.46, Python-enabled GDB 17.1 and Python 3.14.9. Return here.

```sh
set -eo pipefail
export ROOT CARGO_HOME="$ROOT/cache" CARGO_BUILD_JOBS=4
python3 -B build_first.py "$ROOT/run"
python3 -B trace.py "$ROOT/run"
```

[The builder](build_first.py) creates a disposable tree from
[develop](https://github.com/milyin/prebindgen/commit/a8c2a099cbc17bd773529deb0e41b798a22a2c54).
The tree ID is `3e6d0b44ef64c8d106eced3499c4a5de200dab4e`.
Inspect it with `git diff a8c2a099cbc17bd773529deb0e41b798a22a2c54 3e6d0b44ef64c8d106eced3499c4a5de200dab4e`
after building. Only the assignment changes. The compiler still builds
the C entry separately from the Rust writer. The wrapper borrows the
array directly and retains its panic boundary.

## Counting the second replacement

[GDB](steps.gdb) stops at the second warmup write in the
[heap counter](../../heap.c), after the first write has installed
16 matching rows. It steps through returns and enters direct calls.
The [replay](trace.py) disassembles the archived bytes at their link
addresses, checks the executed edges against the recorded offsets and
requires 16 identical null clones and 16 identical old-row drops.
It counts each executed instruction once. This includes both extra
helper calls and their bodies, the previous vector's destruction and
the installation of the replacement. It steps over the common
allocator shim, allocation, string clone and deallocation calls.
Their call instructions count. Their internals are outside the totals.
The C entry adds the same 14 instructions to each modern path through
its first return, including three pushes, three pops and the writer call.

Stack counts include pushes, pops and memory operands on the stack,
one per instruction regardless of width. Address calculations and
implicit return-address traffic are excluded. Calls and returns are
listed separately. In addition to explicit stack operands, `from_iter`
writes its caller's vector through RBX at +0xc1 and +0xc9. In `fold`,
+0x11, +0x14 and +0x3c read iterator state through RDX and RCX,
and +0x10d writes the completed length through RAX. The stack pointer
passed at writer +0x19 and the addresses calculated at `from_iter`
+0x88 and +0xa9 identify those slots. The test column counts
`cmp` and `test`. Conditional jumps also count loop exits driven
by a decrement.

## Measuring the frozen libraries

Proceed only if the unlabelled replacement does less work after
including helpers. Inspect the instruction layouts if using a
different toolchain. Library hashes and addresses can vary.

```sh
python3 -B ../builds.py "$ROOT/run" legacy
python3 -B campaign.py prepare "$ROOT/run"
python3 -B check_clients.py "$ROOT/run"
python3 -B campaign.py sample "$ROOT/run" --cpu 3
python3 -B audit_first.py "$ROOT/run/results"
```

The [ordinary builder](../builds.py) extracts a clean archive at the
same name for each build within a length. It uses the adjusted develop
lock on both modern trees and the legacy lock on
[0.5.1](https://github.com/milyin/prebindgen/commit/5e149f869710dfb71162c5af854c20e3ccb44cef).
Cargo uses `--release --locked --offline --config profile.release.build-override.opt-level=3`.
Both profiles report opt-level 3. C clients use
`-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror`,
`-DLEGACY` only for 0.5.1 and
`-I. -L. -lperftest_c -Wl,-rpath,'$ORIGIN' -ldl`.
Counters add `-DCOUNT` and `counter.c`. Sanitized clients add
`-fsanitize=address,undefined -fno-omit-frame-pointer` and run with
leak detection and UBSan halt on error against release Rust.

[Preparation](campaign.py) matches generated bindings, the linked
writers, the loaded libraries and the modern client binaries. The
[additional checks](check_clients.py) cover ID 55 with both cleanup
policies, conditional ID 7, take and both subscribers. Each measured
launch reports the loaded library, which must be the expected file.
[106](results/106/links.json) and [119](results/119/links.json)
record hashes, tools, profiles, caller loops and link inputs.

The [same sampler](../sample.py) runs legacy, develop and first then
the reverse, swapping starting order every round. The [timing
protocol](../README.md#timing-protocol) uses seed 989 and 16 balanced
rounds per nominal 100 ms series. The 14-byte heap and 13-byte control
labels stay separate. Each process warms up for 100 calls and doubles
the count until reaching 50 ms, then measures twice that count.
CPU 3 and sibling 7 must both be below 10% busy over five seconds
before each series. Entire series with sibling activity at or above
10% are retained and excluded. The replay verifies artifact and
sample hashes, order, counts, checksums and two qualifying series
per caller and length.

Each row in the [tables](tables.md) gives medians over launches,
then the median paired change of round means with inclusive quartiles,
order splits and thread CPU change. Each series needs at least 14
agreeing signs and a magnitude above the inclusive p90 of 32 absolute
within-build repeat changes. A direction requires both quiet series
to clear in the same direction.

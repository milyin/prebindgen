# Short scalar echo on reviewed develop

[Issue 1171](https://github.com/milyin/prebindgen/issues/1171) concerns Kotlin
callers of generated scalar JNI bindings. In the [review](https://github.com/milyin/prebindgen/issues/1042#issuecomment-8138657623)
the checked call `echoScalar(i.toLong(), ::fail)` took 13.26 ns on 0.5.1
and 14.36 ns on develop on one busy CPU. The question is whether the short
loop still loses time under low load.

The two short series confirmed a slowdown on reviewed develop. It lost
29 of 32 pairs with a median change of +1.881%. Both orders favoured
0.5.1. The block median was +2.096% with a sign interval of +0.951% to
+2.818%. The median absolute repeat changes were 0.323% and 0.802%.
The separate long control favoured develop by 0.446%, which does not
resolve short-call cost.

[Raw batches](reviewed/raw.csv) and [activity](reviewed/activity.csv)
include the [initial sample](https://github.com/milyin/prebindgen/tree/a35dff7be6f2bece1bf32864e1ece98c1a24754c/examples/bench-callbacks/echo/initial)
once. The short comparison resumed at series 1 block 5 with identical
hashes. Five short attempts and one long attempt exceeded the load
limits. Each was repeated in the same order.

## Isolating the change

I changed only the generated scalar error route in a local build of
reviewed develop. The fixture's generated Rust and compiled
`CallbackBenchKt` loop matched B. The only generated Kotlin differences
were the body of `echoScalar` and the type of its final native parameter.
Both jars loaded B's **same** release library. In four balanced blocks
the modified wrapper won 8/8 pairs by a median 22.640%
([batches](isolation/raw.csv), [activity](isolation/activity.csv)).
This diagnostic used the working-tree version of the generator edit.
Its jar matched the subsequent clean candidate byte for byte.

The [generator](../../../prebindgen-jni/src/lib.rs) now reuses the
synchronous binding error sink for direct scalar results with only
scalar wire inputs. Successful calls no longer acquire, check and release
a thread-local frame. A native binding failure invokes the sink, which
throws the internal exception already caught by the Kotlin wrapper.
The caller still receives the message through the same handler. Nested
calls have no mutable sink state to overwrite. Domain errors, callback
delivery, consumed inputs and results with cleanup stay on their existing
paths. The comparison isolates this change as a whole. It cannot divide
the gain among thread-local access, status updates and JVM code layout.

## Protocol fixed before timing

Build clean 0.5.1 (A, `5e149f869710dfb71162c5af854c20e3ccb44cef`) and
develop (B, `a44c87f10568f731a7ca24f9f9676d8ef0788550`) once with the
same fixture and tools. Check JNI separately. Pin fresh JVMs to CPU 5
(sibling 1), with 256 MiB initial and maximum heap. Use unchanged
[compare.py](../compare.py) with `--calls --iterations 80000 --warmup 10
--batches 9 --jvms 2` per block. Alternate ABBA and BAAB for eight blocks
in each series, starting ABBA in series 1 and BAAB in series 2. Run the
[1,600,000-call control](../integrated.md#reproduce) separately with the
same schedule and counts of warmup and timed batches.

Sample Linux CPU time throughout. Wait for a low-load window before
each block. Exclude and repeat a whole block in the same order if other
work averages over one logical CPU across this eight-thread host, over
10% busy on the sibling or over 5% competing on the pinned CPU, or a
one-second sample shows over three CPUs busy outside the pinned CPU.
Estimate competing time by subtracting child CPU time from busy time.
Keep excluded blocks separately. No exclusion based on timings.

Use the median ns/call of each JVM. Report adjacent pairs (1–2 and 3–4)
as 100 × (B/A − 1), also split by order. For each build compare its second
and first JVM in the block. Assess echo alone. Use the geometric mean of
both ratios per block to balance order. For the 16 sorted block ratios,
use ranks 4 and 13 as a sign interval for the median (97.87% coverage
assuming independent continuous observations with a common median).
Treat a loss as confirmed if the lower bound exceeds 1, both series and
both pooled orders have positive median paired changes and the pooled
median loss exceeds the larger build's median absolute repeat change.
Investigate and correct such a loss. If both series have nonpositive
median paired changes and the upper bound is at most 1, the loss did
not reproduce. Otherwise run two more short series with the same design
and report all four, using ranks 10 and 23 of 32 for the combined check.
Flag any residual ambiguity. Intervals describe scatter under these
assumptions, with no guarantee after adaptive repetition.

## Build and verification

Linux x86-64 7.0.0-56-generic, i7-7700K (four physical cores, SMT),
Rust 1.93.0 (254b59607), Cargo 1.93.0 (083ac5135), Kotlin/JVM 2.1.0,
Temurin OpenJDK 17.0.21.1+2, Python 3.14.9. The builds used Cargo's
offline release profile without profile or Rust flag overrides.
All three comparison worktrees reported clean. The SHA-256 of the common fixture
(`flat.rs`, `bindings.rs`, `CallbackBench.kt` concatenated) was
`c23bd3f6839c3ea08ddb7b3bf8074ad7548318e245a2529fff591f6713c11f6b`.

| SHA-256 | A | B |
| --- | --- | --- |
| Cargo.lock | `3d72fcd8f5a639cd5dcc7afe998d0d3a3f9a43fcb758942e3cee1e8bfaa1ac30` | `7be8f67dfdcd58f58cfe582300532c5847d46786d77d233de2c325ae6a410ecd` |
| bench.jar | `35b477ab2c595003578569888f04a499a977d0c2e511d08067dfc2169aaf226d` | `5aebba9790828771a93b729d19f46195feb7a2b7b7189fd8385e537f73169ae9` |
| libcallback_bench.so | `a47fa584bfed39a12ec50520974e8cbffac5c3fa566030207fac7edb550c188f` | `a97bc99222250df3a258441248e5f7360abdf2db746d3a84fdfac50f35a338f0` |

Candidate C uses the same lock as B. The clean measured revision was
[`aa53cb9be5400ae62e6d8d1f8df97e207d20ed50`](https://github.com/milyin/prebindgen/commit/aa53cb9be5400ae62e6d8d1f8df97e207d20ed50).
C's jar SHA-256 was
`13ef3ab477ba5d38bb34615695fe2526070d299ebb34eb3fa17255a1d1f5a439`
and its native library SHA-256 was
`f3124689a012a75939bcbdce9eeca60c233a2e242f3f0b299b4fa3253f5f0fac`.
The [compiled loop](../CallbackBench.kt#L67-L71) and generated Rust in C
matched B, including the same two native instructions. The candidate
passed the same checks as B with its own regenerated wrappers.

The [control](../integrated.md#reproduce) compiled to `Echo.class` with SHA-256
`aa940cf21b4f5c1b3cb280408159a0ee9d01d0d67df13a0df9c12008b5908120`.
These hashes identify this build. Paths can affect native library hashes.

* In A and B, `calls$lambda$26(int)` loads the index as a long and
  passes the same singleton error handler to `echoScalar`. The only
  difference in the disassembly is the owner (`BenchKt` on A and
  `FunctionsKt` on B). Bytecode offsets 34, 40 and 61 contain the call,
  comparison against the same index and throw on mismatch. The same
  checked loop runs inside the long control.
* A resets a thread-local error handler, invokes the instance native
  `echoScalar(long, Object)` and checks `failed`. B reserves a thread-local
  frame, calls static `call_echo_scalar_e26326d94c1a83a8` with a long and
  a typed capture, checks status and releases in `finally`. B can reserve
  a separate frame on reentry. Both Rust wrappers call the same
  [identity function](../flat.rs). All three release JNI entries are exactly
  `48 89 d0 c3` (move the third argument to the return register and return).
  This leaves the wrapper and JVM transition as possible sources of a
  difference. Identical native instructions alone cannot establish parity.
* In separate HotSpot compilation traces the level 4 compilation of
  `calls$lambda$26` inlined both Kotlin wrappers at offset 34. A inlined
  the 26-byte acquire method. B inlined the 41-byte acquire and the
  54-byte normal release (offset 185). Its other release sites at 129
  and 195 were marked `too big`. These are bytecode sizes. The traces
  rule out a missing hot wrapper inline in those JVMs, but cannot tell us
  how much the remaining work costs. Neither diagnostic JVM contributes
  any times to the comparison.
* Separate checked JVMs passed `run.py` validation on A and B including
  ownership, callbacks, calls and directions. [Recovery.kt](Recovery.kt)
  passed on both, reentering echo from a live callback and a closed-handler
  error handler, propagating a sentinel exception and checking reuse.
  [CheckInput.kt](../CheckInput.kt) passed on B including malformed UTF-16
  and subsequent successful calls. No JNI warnings appeared.

## Reproduce

From the repository root with the tools above on PATH and Cargo
dependencies cached, follow the scalar part of the
[isolated preparation](../../bench-jni-storage/slice/isolated/prepare.sh).
Use the same CPU topology or adjust the CPU and its sibling together.

```bash
set -eu
w=$(realpath "$(mktemp -d ../echo.XXXXXXXX)")
cb=examples/bench-callbacks
export KOTLINC="$(command -v kotlinc)" CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$w" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$w"
unset CARGO_TARGET_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
for s in A B C; do
    rev=5e149f869710dfb71162c5af854c20e3ccb44cef
    if [[ $s == B ]]; then rev=a44c87f10568f731a7ca24f9f9676d8ef0788550; fi
    if [[ $s == C ]]; then rev=aa53cb9be5400ae62e6d8d1f8df97e207d20ed50; fi
    git worktree add --detach "$w/src-$s" "$rev"
    d="$w/$s"
    mkdir -p "$d/fixture"
    lock="examples/bench-jni-storage/take/${s/C/B}.scalar.lock.snapshot"
    cp "$lock" "$d/fixture/Cargo.lock"
    python3 "$cb/run.py" --checkout "$w/src-$s" --output "$d" --jvms 1 --iterations 1024 --warmup 1 --batches 1
    cmp "$lock" "$d/fixture/Cargo.lock"
    javap -p -c -classpath "$d/bench.jar" CallbackBenchKt > "$d/loop"
    javap -p -classpath "$d/bench.jar" bench.JNINative > "$d/native"
done
for s in B C; do
    d="$w/$s"
    kotlinc -cp "$d/bench.jar" "$cb/CheckInput.kt" -d "$d/check-input.jar"
    java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
        -cp "$d/bench.jar:$d/check-input.jar" CheckInputKt
done
cmp "$w"/{B,C}/loop
cmp "$w"/B/target/release/build/callback-bench-*/out/bindings.rs \
    "$w"/C/target/release/build/callback-bench-*/out/bindings.rs
sed -n '/^public class Echo {/,/^}$/p' "$cb/integrated.md" > "$w/Echo.java"
javac "$w/Echo.java"
for s in A B C; do
    d="$w/$s"
    kotlinc -cp "$d/bench.jar" "$cb/echo/Recovery.kt" -d "$d/recovery.jar"
    java -Xms256m -Xmx256m -Xcheck:jni -Djava.library.path="$d/target/release" \
        -cp "$d/bench.jar:$d/recovery.jar" RecoveryKt
    sed -n '/calls\$lambda\$26(int);/,/lreturn/p' "$d/loop"
    grep -i echo "$d/native"
    out=("$d"/target/release/build/callback-bench-*/out)
    test "${#out[@]}" = 1
    grep -rh -A10 'fun echoScalar' "$out/kotlin"
    sed -n '/fn Java_.*echo.*[sS]calar/,/^}/p' "$out/bindings.rs"
    lib="$d/target/release/libcallback_bench.so"
    objdump -d --disassemble="$(nm -D "$lib" | awk '/echo.*[sS]calar/{print $3}')" "$lib"
done
compare_echo() {
    local root=$1
    (cd "$root" && sha256sum {A,B}/{bench.jar,target/release/libcallback_bench.so,fixture/Cargo.lock} Echo.class > hashes)
    python3 "$cb/echo/measure.py" "$root" short 1
    python3 "$cb/echo/measure.py" "$root" long 1
    # If the first two short series are ambiguous, repeat with short 3.
    (cd "$root" && sha256sum -c hashes)
    mkdir "$root/export"
    python3 "$cb/echo/results.py" --export "$root" "$root/export"
}
compare_echo "$w"

# Change the jar only, keeping B's native library on both sides.
mkdir -p "$w/isolation/B" "$w/isolation/export"
ln -s ../B "$w/isolation/A"
ln -s ../../B/target "$w/isolation/B/target"
ln -s ../../C/bench.jar "$w/isolation/B/bench.jar"
ln -s ../../C/results.json "$w/isolation/B/results.json"
python3 "$cb/echo/measure.py" "$w/isolation" isolate
python3 "$cb/echo/results.py" --isolate --export "$w/isolation" "$w/isolation/export"

# Compare the complete candidate with the same A.
mkdir "$w/final"
(cd "$w/final" && ln -s ../A A && ln -s ../C B && ln -s ../Echo.class Echo.class)
compare_echo "$w/final"
```

After a pause between blocks, keep the same host, jars, native libraries,
control and logs. Append `--resume` to the interrupted measurement command,
for example `python3 "$cb/echo/measure.py" "$w" short 1 --resume`.
It verifies the saved hashes and replays the launch order, retrying an
excluded attempt in the same order. A directory without a matching
activity row signals a mid-block interruption. Preserve those files and
start fresh in a different directory in that case.

For a separate compilation trace on each build, run outside timing windows.

```bash
for s in A B; do
    d="$w/$s"
    taskset -c 5 java -XX:+UnlockDiagnosticVMOptions -XX:+PrintInlining -XX:+PrintCompilation \
        -Xms256m -Xmx256m -Djava.library.path="$d/target/release" \
        -jar "$d/bench.jar" 80000 10 9 calls > "$d/inlining.log" 2>&1
    grep -E 'calls\$lambda\$26|echoScalar|call_echo_scalar|::acquire|::release|SINK,' "$d/inlining.log"
done
```

## Reading the files

[measure.py](measure.py) waits for a two-second sample with at most
one busy CPU and at most 10% busy on each thread of the selected core.
It pins the whole comparison process including its children. Each short
block runs one two-variant comparison, so the second round reverses the
first. Each long block runs four separate control JVMs. The monitor stays
outside the pinned process. It reads `/proc/stat` at both ends and every
second during the block, counting user, nice, system, IRQ, soft IRQ and
steal ticks. It uses `getrusage(RUSAGE_CHILDREN)` for the process tree.

* `activity.csv` lists attempts in launch order. `seconds` is wall time,
  `child_cpu` is CPU seconds, and `host`, `pinned` and `sibling` are
  busy CPU seconds per second including the benchmark. Subtract
  `child_cpu / seconds` from host and pinned for outside load. Tick
  resolution can produce small negative estimates. `peak` is the maximum
  load outside the selected logical CPU over full one-second samples.
  `quiet=0` marks a discarded attempt. The next attempt repeats its order.
* [results.py](results.py) joins the original logs to the schedule and
  compares every short sample and JVM median with the runner JSON.
  `raw.csv` stores all attempts, keyed by suite, series, block and attempt.
  Position is the launch within a block. Each case has nine integer
  nanosecond totals in batch order. Divide by the call count for ns/call.
  The short sink is 19 × (3 × 80,000 + 2 × 5,000) = 4,750,000. The
  isolated long control invokes only the checked lambda and has no sink.
  Run `python3 examples/bench-callbacks/echo/results.py DIRECTORY` on
  the two CSV files to recheck the schedule, load flags, counts and
  sinks and print the paired summaries for the accepted blocks.

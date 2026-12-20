# Reproduce the live-read comparison

Use Linux x86-64, Rust 1.93.0, Kotlin 2.1.0, Temurin 17.0.21.1+2,
Python 3 and the offline dependencies for both lock snapshots. Put
`java`, `javap` and `kotlinc` on PATH. Start in the repository root.
Use the [driver](https://github.com/milyin/prebindgen/tree/007b0c19556c2b8ecfe8393f781891bea472b592/examples/bench-gc-handles/comparison)
in separate detached worktrees. Only the B pin in each runner changes.

## Replay archived results and both new comparisons

```sh
d=examples/bench-gc-handles/comparison
e=examples/bench-gc-handles/reads
python3 -B "$d/analyze.py" --rounds
for run in before after; do
    python3 -B "$d/analyze.py" --rounds "$e/$run/samples.csv"
done
```

The original comparison uses B `1fc74d2704b5484827ec374aa873a9e89698f53f`.
The analyzer checks the order, case, count, sum, positive times
and median of every JVM row. To inspect the batch positions separately
and verify measured totals, run

```sh
set -- "$e/before" "$e/after"
python3 - "$@" <<'PY'
import csv
from pathlib import Path
from statistics import median
import sys

for folder in sys.argv[1:]:
    with (Path(folder) / "samples.csv").open() as stream:
        rows = list(csv.DictReader(stream))
    for build in "AB":
        for case in ("plain-read", "managed-read", "plain-close", "managed-close"):
            group = [r for r in rows if r["build"] == build and r["case"] == case]
            counts = sum(int(r["count"]) * 9 for r in group)
            sinks = sum(int(r["sink"]) * 9 for r in group)
            assert len(group) == 48
            assert (counts, sinks) == ((108000000, 756000000) if case.endswith("read")
                                       else (21600000, 21600000))
            profile = [median(int(r[f"ns{i}"]) / int(r["count"]) for r in group)
                       for i in range(9)]
            print(folder, build, case, counts, sinks, *[round(t, 3) for t in profile])
PY
```

## Fresh comparisons

Use new output directories. Run serially and leave builds idle while
timing. The driver uses default `cargo build --offline --release` and
`kotlinc -include-runtime`. It validates each lock, runs checked JNI
on the traced and untraced artifacts, then pins the controller and all
timing JVMs to the lowest allowed CPU. It rechecks timed hashes afterwards.
Build locations can change library hashes.

```sh
set -e
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
d=examples/bench-gc-handles/comparison
driver=007b0c19556c2b8ecfe8393f781891bea472b592
for run in before after; do
    case "$run" in
        before) rev=3b2dd1d5a80f68da964d53b4cf2a5e718061798b ;;
        after) rev=a7ff2d4885bf9cb723ad5aba06d86d947a3b0fa3 ;;
    esac
    o="$PWD/target/$run"
    mkdir -p "$o"
    git worktree add --detach "$o/driver" "$driver"
    git worktree add --detach "$o/A-src" 5e149f869710dfb71162c5af854c20e3ccb44cef
    git worktree add --detach "$o/B-src" "$rev"
    (
        cd "$o/driver"
        python3 -B "$d/analyze.py" --rounds
        sed -i "s/1fc74d2704b5484827ec374aa873a9e89698f53f/$rev/" "$d/run.py"
        python3 -B "$d/run.py" "$o"
        python3 -B "$d/analyze.py" --rounds "$o/samples.csv"
    )
done
```

## Isolate capture overhead

The exploratory probe used a copy of the before build's generated Kotlin,
the original caller and the **same untraced develop library** for every
launch. The timed artifacts stayed unchanged. The following commands
recreate the probe and print the data behind [probe.csv](probe.csv).
The CSV labels the original JAR `develop` and the modified one `probe`,
numbering the four launches from one. The original probe JAR SHA-256 was
`d509e0801a2dbbf547023622a8f483995f96b36f5ca52f6b359ee56f8569fe01`.

```sh
(
o=target/before
mkdir -p target/probe
cp "$o"/B/target/release/build/callback-bench-*/out/kotlin/bench/*.kt target/probe/
cd target/probe
sed -i '/internal class HandleValidationFailure/s/$/ { companion object { fun bindingError(message: String, committed: Boolean) { throw HandleValidationFailure(message) } } }/' NativeHandle.kt
sed -i '/_value_/s/returns: Return_[A-Za-z0-9_]*/returns: HandleValidationFailure.Companion/' JNINative.kt
sed -i '/^private fun .*_value_.*(t: /,$ {
 /val returnCapture =/d
 /^    try {$/d
 s/try { returnCapture }/try { bench.HandleValidationFailure }/
 /if (returnCapture.status == 2)/,+1d
 /finally { returnCapture.release()/d
}' Token*.kt
kotlinc *.kt "../before/driver/$d/Bench.kt" -include-runtime -d bench.jar
flags="-Xms256m -Xmx256m -XX:+UseG1GC -Xbatch -Djava.library.path=../before/B/target/release"
java $flags -Xcheck:jni -jar bench.jar check
for jar in ../before/B/bench.jar bench.jar bench.jar ../before/B/bench.jar ; do
 taskset -c 0 java $flags -jar "$jar" 10 9 250000 50000 | sed "s#^#$jar,#"
done

for name in ../before/B .; do
    taskset -c 0 java $flags -XX:+UnlockDiagnosticVMOptions -XX:+LogCompilation \
        -XX:LogFile="$name/jit.xml" -XX:+PrintCompilation \
        -jar "$name/bench.jar" 10 9 250000 50000 > "$name/jit.log"
    grep -E '^0,[01],|BenchKt::main @ 336' "$name/jit.log" | tail -6
done
)
```

Inspect the last `BenchKt main` compilation at `osr_bci='336'` in
each diagnostic XML. Match each `eliminate_lock` with `class='lock'`
to its nested `jvms` method IDs within that task. Inspect the generated
helpers and native validation with

```sh
for build in target/before/B target/after/B; do
    javap -p -c -classpath "$build/bench.jar" bench.TokenKt bench.TokenGcKt
    objdump -d "$build/target/release/libcallback_bench.so" |
        grep -A16 -E '<Java_bench_JNINative_call_1token_1(gc_1)?value_.*>:$'
done
```

## Regression checks

Run separately from timing in a clean checkout with fresh output directories.

```sh
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
cargo test -p prebindgen-jni -p prebindgen-jni-runtime -p prebindgen-runtime
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
python3 examples/record-generated.py --check
SANITIZE=1 python3 examples/check.py
java -Xcheck:jni -Djava.library.path=target/debug \
    -jar target/boundary-tests/covertest-kotlin.jar handle-lifecycle
python3 examples/bench-bulk/run.py --output target/bulk-verify --target-dir target/bulk-build \
    --fetch --check-generated --check-jni --jvms 2 --warmup 1 --batches 1 --target-ms 2
python3 examples/bench-callbacks/run.py --output target/callback-check \
    --jvms 1 --iterations 1024 --warmup 1 --batches 1
```

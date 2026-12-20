# Reproduce the handle lifecycle checks

Run from the root of this delivery. Use Linux x86-64, Rust 1.93.0, Kotlin
2.1.0, Temurin 17.0.21.1+2 and the offline cache described in the
[external driver instructions](https://github.com/milyin/prebindgen/blob/007b0c19556c2b8ecfe8393f781891bea472b592/examples/bench-gc-handles/comparison/README.md#validation-and-replay).
Put `java`, `javap` and `kotlinc` on PATH. The driver comes from
https://github.com/milyin/prebindgen/pull/1089 and is used only in
detached worktrees. Fetch its commit if necessary.

## Validation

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
```

The bulk benchmark checks a separate set of generated Rust and Kotlin
files. Run its checked-JNI smoke test from a clean commit with a fresh
output directory. These runs are for correctness only.

```sh
python3 examples/bench-bulk/run.py --output target/bulk-verify --fetch \
  --check-generated --check-jni --jvms 2 --warmup 1 --batches 1 --target-ms 2
```

## Replay and clean comparison

Use fresh output directories. Run the comparisons serially with other
builds idle during timing. Only the B commit check changes in the second
driver. Both copies use the original A and B dependency locks.

```sh
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
driver=007b0c19556c2b8ecfe8393f781891bea472b592
a=5e149f869710dfb71162c5af854c20e3ccb44cef
base=1fc74d2704b5484827ec374aa873a9e89698f53f
candidate=83ac039b8edd9efb6f704afa561e6c304345b604
d=examples/bench-gc-handles/comparison
e=examples/bench-gc-handles/lifecycle
mkdir -p target
git worktree add --detach target/before-driver "$driver"
git worktree add --detach target/after-driver "$driver"
sed -i "s/$base/$candidate/" "target/after-driver/$d/run.py"
python3 -B "target/before-driver/$d/analyze.py" --rounds
for run in before after; do
    b=$base
    if test "$run" = after; then b=$candidate; fi
    code=target/$run-driver/$d
    python3 -B "$code/analyze.py" --rounds "$e/$run/samples.csv"
    o=target/$run-driver/target/handles
    mkdir -p "$o"
    git worktree add --detach "$o/A-src" "$a"
    git worktree add --detach "$o/B-src" "$b"
    python3 -B "$code/run.py" "$o"
    python3 -B "$code/analyze.py" --rounds "$o/samples.csv"
done
```

The runner checks clean revisions and locks, builds offline in default
Cargo release mode, compiles Kotlin with `-include-runtime`, checks each
revision in a fresh JVM with drop tracing, rebuilds without tracing and
checks again. Only those validation processes add `-Xcheck:jni`.
The untraced artifacts are hashed before and after timing. Local paths
can affect rebuilt hashes.

## Separate diagnostics

Use the untraced artifacts after the timed runs. The stage probe compiles
against the generated internal names at these commits. The JIT probe reads
the last HotSpot OSR compilation at bytecode index 336 of the unchanged
benchmark main method. Keep the local XML logs private as they include
process details. Only CSV data is needed for review.

```sh
before=target/before-driver/target/handles
after=target/after-driver/target/handles
python3 -B "$e/diagnose.py" "$before" "$after" target/probes
for build in "$before/B" "$after/B"; do
    javap -p -c -classpath "$build/bench.jar" bench.TokenKt
    objdump -d "$build/target/release/libcallback_bench.so" |
        grep -A26 -E '<Java_bench_JNINative_(call_1token_1(gc_1)?new_|drop_1Token).*>:$'
done
```

## Injected constructor failure

Use a disposable build of the candidate fixture, separate from the
timing outputs. Append the external driver's traced destructors. In a
copy of the generated Kotlin only, fail before the superclass constructor
accepts ownership. The original throwable must escape and each destructor
must finish before its corresponding catch marker. Also try rejected
encodings at the generated typed drop entry on this x86-64 fixture.

```sh
code=target/after-driver/$d
o=target/reject
mkdir -p "$o/fixture" "$o/rollback"
cp "$code/B.lock.snapshot" "$o/fixture/Cargo.lock"
python3 -B - "$code" "$after/B-src" "$o" <<'PY'
from pathlib import Path
import shutil
import sys
driver, checkout, out = map(Path.resolve, map(Path, sys.argv[1:]))
sys.path.insert(0, str(driver))
import run
generated, _ = run.prepare(checkout, out, driver, "Bench.kt", (driver / "drop.rs").read_text())
for source in (generated / "kotlin/bench").glob("*.kt"):
    shutil.copy(source, out / "rollback")
PY
sed -i 's/: bench.NativeHandle(raw)/: bench.NativeHandle(reject(raw))/;s/: bench.GcNativeHandle(raw,/: bench.GcNativeHandle(reject(raw),/' "$o"/rollback/Token*.kt
kotlinc "$o"/rollback/*.kt "$e/Reject.kt" -include-runtime -d "$o/reject.jar"
java -Xcheck:jni -Djava.library.path="$o/target/release" -jar "$o/reject.jar"
```

Observed in order with no checked-JNI warning

```text
plain drop -41
plain caught
managed drop 42
managed caught
rollback and invalid drop PASS
```

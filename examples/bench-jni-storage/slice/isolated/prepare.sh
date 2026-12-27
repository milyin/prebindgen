#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../..")
here="$bench/layout"
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
export CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
unset CARGO_TARGET_DIR
revision() {
    case $1 in
        A) echo 5e149f869710dfb71162c5af854c20e3ccb44cef ;;
        B) echo 7e4f562ffddeed5187ff8264a66b03ace9e9d938 ;;
        D) echo d34906ab254f0ff87c581795f3a194043dc43c8a ;;
    esac
}

for side in A B D; do
    rev=$(revision "$side")
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
    )
done
cp "$bench/compile.sh" "$out/"
# Compile all four entry points into each jar before any measurements.
sed 's/"check" -> verify()/"check" -> { verifyBatches(); verify() }/
     /"time" -> timeCalls()/a\    "slice" -> timeSlices()\n    "vector" -> timeVectors()\n    "batch" -> timeBatches()
     s/expected check or time/unknown workload/' "$bench/Bench.kt" > "$out/Bench.kt"
cat "$bench/isolation/Batch.kt" "$here/isolation/Isolated.kt" >> "$out/Bench.kt"
bash "$out/compile.sh" "$out"
diff -qr "$out/B/examples/perftest-kotlin/generated" "$out/B"/target/release/build/perftest-kotlin-*/out
mkdir "$out/snapshot"
git archive 5e149f869710dfb71162c5af854c20e3ccb44cef examples/perftest-kotlin | tar -x -C "$out/snapshot"
diff -qr "$out/snapshot/examples/perftest-kotlin" "$out/A/examples/perftest-kotlin"
diff -qr "$out/D/examples/perftest-kotlin/generated" "$out/D"/target/release/build/perftest-kotlin-*/out
cmp "$out/"{B,D}/examples/perftest-kotlin/generated/bindings.rs

for pair in release direct; do
    mkdir "$out/$pair"
    side=A
    if [[ $pair == direct ]]; then side=B; fi
    ln -s "../$side" "$out/$pair/A"
    ln -s ../D "$out/$pair/B"
done
sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/compile-d.sh"
bash "$out/compile-d.sh" "$out/direct"
bash "$bench/integrated/check.sh" "$out"
(cd "$out" && sha256sum {A,B,D}/{bench.jar,target/release/libperftest_kotlin.so} D/smoke.jar > sha256.txt)

# The owned-input benchmark records Git revisions from clean worktrees.
cb=examples/bench-callbacks
for side in A B D; do
    rev=$(revision "$side")
    git worktree add -q --detach "$out/owned-$side" "$rev"
    dest="$out/$side/scalar"
    lock="$bench/take/${side/D/B}.scalar.lock.snapshot"
    mkdir -p "$dest/fixture"
    cp "$lock" "$dest/fixture/Cargo.lock"
    python3 "$cb/run.py" --checkout "$out/owned-$side" --output "$dest" --jvms 1 --iterations 1024 --warmup 1 --batches 1
    cmp "$lock" "$dest/fixture/Cargo.lock"
    git worktree remove "$out/owned-$side"
done
kotlinc -cp "$dest/bench.jar" "$cb/CheckInput.kt" -d "$dest/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$dest/target/release" -cp "$dest/bench.jar:$dest/check-input.jar" CheckInputKt

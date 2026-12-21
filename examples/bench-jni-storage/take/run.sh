#!/usr/bin/env bash
# Run from the repository root with a fresh destination and CPU 4 available.
set -euo pipefail
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
unset CARGO_TARGET_DIR
here=$(realpath "$(dirname "$0")")
bench=$(dirname "$here")
mkdir -p "$1"
out=$(realpath "$1")
for side in A B D; do
    case $side in
        A) rev=5e149f869710dfb71162c5af854c20e3ccb44cef ;;
        B) rev=2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0 ;;
        D) rev=5839f3b41a246232b2253e598e44fb0c4bbd393c ;;
    esac
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
    )
done
bash "$bench/compile.sh" "$out"
mkdir "$out/baseline" "$out/direct"
ln -s ../A "$out/baseline/A"
ln -s ../B "$out/direct/A"
for pair in baseline direct; do ln -s ../D "$out/$pair/B"; done
# Compile only D using the same Kotlin inputs as B. Keep A and B intact.
sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/compile-d.sh"
cp "$bench/Bench.kt" "$out/"
bash "$out/compile-d.sh" "$out/baseline"
cmp "$out/"{B,D}/target/release/build/perftest-kotlin-*/out/bindings.rs
bash "$here/prepare-controls.sh" "$out"

for pair in . baseline direct; do
    python3 "$bench/measure.py" "$out/$pair"
    python3 "$bench/summarize.py" "$out/$pair/results.csv"
    python3 "$bench/summarize.py" --late "$out/$pair/results.csv"
done
python3 "$here/controls.py" "$out"
python3 "$here/controls.py" "$out/controls.csv"
cmp "$out/"{B,D}/scalar/bench.jar
"${KOTLINC:-kotlinc}" -cp "$out/B/scalar/bench.jar" "$here/Shared.kt" -d "$out/shared.jar"
python3 "$here/shared.py" "$out"
python3 "$here/shared.py" "$out/shared.csv"

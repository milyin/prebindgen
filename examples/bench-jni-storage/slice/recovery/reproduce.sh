#!/usr/bin/env bash
# From the repository root, use a fresh destination and CPU 4.
set -euo pipefail
bench=examples/bench-jni-storage
mkdir -p "$(dirname "$1")"
mkdir "$1"
out=$(realpath "$1")
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
unset CARGO_TARGET_DIR

build() {
    local dir=$1 side=$2 rev=$3
    mkdir -p "$out/$dir/$side"
    git archive "$rev" | tar -x -C "$out/$dir/$side"
    cp "$bench/$side.lock.snapshot" "$out/$dir/$side/Cargo.lock"
    (cd "$out/$dir/$side" && cargo build --locked --offline --release -p perftest-kotlin)
}

build original A 5e149f869710dfb71162c5af854c20e3ccb44cef
build original B 2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0
bash "$bench/compile.sh" "$out/original"
build reviewed B 07607d5890a80a3926f586fdf971b3c2ea6db258
build revised B b36914151afeba922b5257b2245ad83bf2ceacdc
for dir in reviewed revised; do
    # Compile each develop-based jar once using the B imports.
    sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/$dir/compile.sh"
    cp "$bench/Bench.kt" "$out/$dir"
    bash "$out/$dir/compile.sh" "$out/$dir"
done

compare() {
    local dir="$out/$1"
    mkdir "$dir"
    ln -s "../$2" "$dir/A"
    ln -s ../revised/B "$dir/B"
    python3 -B "$bench/measure.py" "$dir" | tee "$dir/run.log"
    python3 -B "$bench/summarize.py" "$dir/results.csv"
    python3 -B "$bench/summarize.py" --pairs "$dir/results.csv" > "$dir/pairs"
}
compare baseline original/A
compare develop original/B
compare buffers reviewed/B

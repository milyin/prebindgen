#!/usr/bin/env bash
# Run from the repository root with a fresh destination and CPU 4 available.
set -euo pipefail
bench=examples/bench-jni-storage
mkdir -p "$1"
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

measure() {
    local dir="$out/$1"
    python3 -B "$bench/measure.py" "$dir" | tee "$dir/run.log"
    python3 -B "$bench/summarize.py" "$dir/results.csv"
    python3 -B "$bench/summarize.py" --pairs "$dir/results.csv" > "$dir/pairs"
}

# Both retained handlers already ship in all three develop-based archives.
build original A 5e149f869710dfb71162c5af854c20e3ccb44cef
build original B 2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0
bash "$bench/compile.sh" "$out/original"
measure original

build packed B b72526bddd48a42ec24c441813d4092d43f01814
build candidate B 07607d5890a80a3926f586fdf971b3c2ea6db258
for dir in packed candidate; do
    # Compile only the new B. Reuse the exact baseline bytes.
    sed 's/for side in A B/for side in B/' "$bench/compile.sh" > "$out/$dir/compile.sh"
    cp "$bench/Bench.kt" "$out/$dir"
    bash "$out/$dir/compile.sh" "$out/$dir"
done
ln -s ../original/A "$out/candidate/A"
measure candidate

compare() {
    mkdir "$out/$1"
    ln -s "../$2/B" "$out/$1/A"
    ln -s "../$3/B" "$out/$1/B"
    measure "$1"
}
compare transport original packed
compare bounds packed candidate
compare integrated original candidate

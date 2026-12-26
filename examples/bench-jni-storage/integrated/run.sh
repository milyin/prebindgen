#!/usr/bin/env bash
# Run from the repository root with a fresh destination and CPU 4 available.
set -euo pipefail
export CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
unset CARGO_TARGET_DIR
here=$(realpath "$(dirname "$0")")
bench=$(dirname "$here")
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
for side in A B D; do
    case $side in
        A) rev=5e149f869710dfb71162c5af854c20e3ccb44cef ;;
        B) rev=2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0 ;;
        D) rev=10ab1731e6b995e087aa0b46139533c03d6bf5a3 ;;
    esac
    git worktree add --detach "$out/owned-$side" "$rev"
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

bash "$here/check.sh" "$out"
PYTHONPATH="$bench" python3 - "$out" <<'PYTHON'
from measure import launch
from pathlib import Path
import sys
for side in "ABD":
    assert launch(Path(sys.argv[1]) / side, "check") == ["OK"]
PYTHON
bash "$here/prepare.sh" "$out"
bash "$here/measure.sh" "$out"
(
    cd "$out"
    sha256sum {A,B,D}/{bench.jar,target/release/libperftest_kotlin.so,controls.jar,scalar/bench.jar,scalar/target/release/libcallback_bench.so} \
        shared.jar D/{smoke.jar,check-input.jar} > sha256.txt
)

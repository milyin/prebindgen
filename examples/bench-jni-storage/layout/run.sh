#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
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
        B) rev=ce7083398beb91c7e33dbef0dad175551206bb24 ;;
        D) rev=7e4f562ffddeed5187ff8264a66b03ace9e9d938 ;;
    esac
    mkdir "$out/$side"
    git archive "$rev" | tar -x -C "$out/$side"
    (
        cd "$out/$side"
        cp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$bench/${side/D/B}.lock.snapshot" Cargo.lock
    )
done

# Use the integrated harness's pair layout and import selection for D.
bash "$bench/compile.sh" "$out"
mkdir "$out/baseline" "$out/direct"
ln -s ../A "$out/baseline/A"
ln -s ../B "$out/direct/A"
for pair in baseline direct; do ln -s ../D "$out/$pair/B"; done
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
    print(side, "checked JNI passed")
PYTHON
(
    cd "$out"
    sha256sum {A,B,D}/{bench.jar,target/release/libperftest_kotlin.so,recovery.jar} \
        D/smoke.jar > sha256.txt
)
for pair in baseline direct; do
    python3 "$bench/measure.py" "$out/$pair"
done
(cd "$out" && sha256sum -c sha256.txt)

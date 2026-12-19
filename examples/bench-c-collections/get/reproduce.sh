#!/usr/bin/env bash
# Run from the repository root with a fresh output directory and allowed CPU.
set -euo pipefail
out=$(realpath "${1:?supply an empty directory}")
cpu=${2:-6}
get=examples/bench-c-collections/get
fixture=14b36e1a64817d9a3dafce822702fd33197c2fd4
base=af5fbe3ef23b89b59de469b3a6410d29d51dcdd1
candidate=062fbf94bbea36005d8ceb4dba08bc4e9ce4252c
comparison=92058ed1cf960dbd0dcadb1bbdce8b241f361c8f

mkdir -p "$out"
git worktree add --detach "$out/fixture" "$fixture"
export PYTHONPATH="$out/fixture/examples/bench-c-collections/storage"
# Reuse the three-build scheduler and verifier. Only the candidate pin changes.
git show "$comparison:examples/bench-c-collections/slice/compare.py" > "$out/compare.py"
sed -i "s/d44ce9afb4f22ee9de496c041d8acca33c1e2cad/$candidate/" "$out/compare.py"

# The renamed example helper depends on CanonMillis, absent from the pinned
# benchmark source. Adjust only the two disposable develop-style exports.
mkdir "$out/shim"
cat > "$out/shim/cargo" <<'SH'
#!/bin/sh
set -eu
if [ "$1" = build ] && [ -d prebindgen-declarations ]; then
    sed -i '/^cov_helpers = /d' examples/perftest-c/Cargo.toml
    "$REAL_CARGO" tree --offline -p perftest-c >/dev/null
    echo '2abec44b72c65ec3d9b31a1c4982deca231ba943f6a4788952f09d90ede1f518  Cargo.lock' | sha256sum -c - >&2
fi
exec "$REAL_CARGO" "$@"
SH
chmod +x "$out/shim/cargo"
(
    export REAL_CARGO="$(command -v cargo)" CARGO_BUILD_JOBS=5
    export PATH="$out/shim:$PATH"
    python3 -B "$PYTHONPATH/run.py" "$out/base" --offline --cpu "$cpu" --develop "$base"
    python3 -B "$PYTHONPATH/run.py" "$out/candidate" --offline --cpu "$cpu" --develop "$candidate"
)
python3 -B "$out/compare.py" "$out/results" "$out/base" "$out/candidate"
python3 -B "$out/compare.py" "$out/results"

for side in "$out/base/legacy" "$out/base/develop" "$out/candidate/develop"; do
    flags=(-std=gnu11 -O3 -Wall -Wextra -Werror -I"$PYTHONPATH" -I"$side")
    if [[ $side == */legacy ]]; then flags+=(-DLEGACY); fi
    link=(-L"$side" -lperftest_c '-Wl,-rpath,$ORIGIN' -ldl)
    cc "${flags[@]}" "$get/ownership.c" "${link[@]}" -o "$side/owners"
    valgrind --quiet --leak-check=full --error-exitcode=9 "$side/owners"
    cc "${flags[@]}" -DCOUNT "$PYTHONPATH/counter.c" "$get/ownership.c" "${link[@]}" -o "$side/releases"
    "$side/releases"
done

deps="$out/candidate/develop/source/target/release/deps"
flat=("$deps"/libperftest_flat-*.rlib)
[[ ${#flat[@]} == 1 ]]
cc -O3 -c "$PYTHONPATH/counter.c" -o "$out/counter.o"
for kind in count time; do
    opts=()
    if [[ $kind == count ]]; then opts=(--cfg count -C "link-arg=$out/counter.o"); fi
    rustc --edition 2021 -O "$get/phases.rs" -L "dependency=$deps" \
        --extern "perftest_flat=${flat[0]}" "${opts[@]}" -o "$out/phases-$kind"
    taskset -c "$cpu" "$out/phases-$kind" > "$out/results/phases-$kind.csv"
done

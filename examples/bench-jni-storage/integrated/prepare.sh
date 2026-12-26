#!/usr/bin/env bash
# Build the owned callers once. Their scalar functions also serve Controls.kt.
set -euo pipefail
out=$(realpath "$1")
cb=examples/bench-callbacks
take=examples/bench-jni-storage/take
for side in A B D; do
    dest="$out/$side"
    lock="$take/${side/D/B}.scalar.lock.snapshot"
    mkdir -p "$dest/scalar/fixture"
    cp "$lock" "$dest/scalar/fixture/Cargo.lock"
    python3 "$cb/run.py" --checkout "$out/owned-$side" --output "$dest/scalar" \
        --jvms 1 --iterations 1024 --warmup 1 --batches 1
    cmp "$lock" "$dest/scalar/fixture/Cargo.lock"
    git worktree remove "$out/owned-$side"
    grep '^import ' "$dest/Bench.kt" > "$dest/Controls.kt"
    cat "$take/Controls.kt" >> "$dest/Controls.kt"
    "${KOTLINC:-kotlinc}" -cp "$dest/bench.jar:$dest/scalar/bench.jar" \
        "$dest/Controls.kt" -d "$dest/controls.jar"
done
"${KOTLINC:-kotlinc}" -cp "$dest/scalar/bench.jar" "$cb/CheckInput.kt" -d "$dest/check-input.jar"
java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path="$dest/scalar/target/release" \
    -cp "$dest/scalar/bench.jar:$dest/check-input.jar" CheckInputKt
cmp "$out/"{B,D}/scalar/bench.jar
"${KOTLINC:-kotlinc}" -cp "$out/B/scalar/bench.jar" "$take/Shared.kt" -d "$out/shared.jar"

#!/usr/bin/env bash
# Run from the repository root with an unused output directory.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
out=$(realpath "$1")
mkdir "$out" "$out/tmp"
export TMPDIR="$out/tmp" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3
unset CARGO_TARGET_DIR
python3 -B "$here/trees.py" "$out" > "$out/pins"
cmp "$here/pins" "$out/pins"
while read -r side tree; do
    mkdir "$out/work"
    git archive "$tree" | tar -xf - -C "$out/work"
    (
        cd "$out/work"
        cp ../develop.lock Cargo.lock
        cargo tree --locked --offline -p perftest-kotlin | sed "s|$out/work|WORK|g" > dependencies.txt
        for lang in kotlin c; do
            cargo build --release --locked --offline --config profile.release.build-override.opt-level=3 -p "perftest-$lang"
        done
        cmp ../develop.lock Cargo.lock
        for lang in kotlin c; do
            diff -qr "examples/perftest-$lang/generated" target/release/build/perftest-"$lang"-*/out
        done
    )
    mv "$out/work" "$out/$side"
done < "$out/pins"
for side in A D; do
    cmp "$out/B/dependencies.txt" "$out/$side/dependencies.txt"
    for lang in kotlin c; do
        diff -qr "$out/B/examples/perftest-$lang/generated" "$out/$side/examples/perftest-$lang/generated"
    done
done

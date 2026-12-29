#!/usr/bin/env bash
# From the repository root, build all three archives at the same absolute path.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
out=$(realpath "$1")
export LC_ALL=C TMPDIR="$out/tmp" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3
unset CARGO_TARGET_DIR
work="$out/work"
test "${#work}" = 106
test "${#CARGO_HOME}" = 92
rustc -V | grep 01f6ddf75
cargo -V | grep 083ac5135
mkdir "$out" "$out/tmp"
python3 -B "$here/../hint/trees.py" "$out" > "$out/modern"
cmp "$here/../hint/pins" "$out/modern"
{ head -1 "$here/../jni/pins"; grep '^[BD] ' "$out/modern"; } > "$out/pins"
cmp "$here/pins" "$out/pins"
while read -r side tree; do
    mkdir "$work"
    git archive "$tree" | tar -xf - -C "$work"
    lock="$out/develop.lock"
    if [[ $side == A ]]; then lock=$(realpath examples/bench-jni-storage/A.lock.snapshot); fi
    (
        cd "$work"
        cp "$lock" Cargo.lock
        cargo tree --locked --offline -p perftest-kotlin | sed "s|$work|WORK|g" > dependencies.txt
        for lang in kotlin c; do
            cargo build --release --locked --offline --config profile.release.build-override.opt-level=3 -p "perftest-$lang"
        done
        cmp "$lock" Cargo.lock
    )
    mv "$work" "$out/$side"
    if [[ $side == A ]]; then
        mkdir "$out/original"
        git archive "$tree" examples/perftest-c/{generated,include} | tar -xf - -C "$out/original"
        for dir in generated include; do
            diff -qr "$out/"{original,A}/examples/perftest-c/"$dir"
        done
    else
        for lang in kotlin c; do
            diff -qr "$out/$side/examples/perftest-$lang/generated" "$out/$side"/target/release/build/perftest-"$lang"-*/out
            diff -qr "$out/"{B,"$side"}/examples/perftest-"$lang"/generated
        done
    fi
done < "$out/pins"
cmp "$out/"{B,D}/dependencies.txt

#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../../..")
mkdir -p "$1"
out=$(realpath "$1")
mkdir "$out/tmp"
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"
export CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
develop=70a47ccb21a3226fd21c1a6259257b0913fd8bda
release=5e149f869710dfb71162c5af854c20e3ccb44cef
fixture=examples/perftest-flat/src/labelled_storage.rs

# Same develop lock as getters/prepare.sh.
sed '/^name = "example-cbindgen"$/,/^]$/ {
    /^ "prebindgen-c",$/a\ "prebindgen-declarations",
}' "$bench/B.lock.snapshot" > "$out/develop.lock"

# Reuse the absolute source path but never the build directory or its contents.
for side in D S V B A; do
    rev=$develop
    lock="$out/develop.lock"
    if [[ $side == A ]]; then
        rev=$release
        lock="$bench/A.lock.snapshot"
    fi
    mkdir "$out/work"
    git archive "$rev" | tar -x -C "$out/work"
    (
        cd "$out/work"
        case $side in
            S) sed -i '86d' "$fixture" ;;       # single hint only
            V) sed -i '57d' "$fixture" ;;       # vector hint only
            B) sed -i '57d;86d' "$fixture" ;;   # neither
        esac
        if [[ $side != D && $side != A ]]; then
            diff -qr --exclude=target --exclude=Cargo.lock ../D . > ../changes || test $? = 1
            diff -u <(echo "Files ../D/$fixture and ./$fixture differ") ../changes
            diff -U1 "../D/$fixture" "$fixture" > "../$side.diff" || test $? = 1
            cat "../$side.diff"
            count=1
            if [[ $side == B ]]; then count=2; fi
            test "$(grep -Fxc -- '-#[inline]' "../$side.diff")" = "$count"
        fi
        cp "$lock" Cargo.lock
        cargo build --locked --offline --release -p perftest-kotlin
        cmp "$lock" Cargo.lock
    )
    mv "$out/work" "$out/$side"
done

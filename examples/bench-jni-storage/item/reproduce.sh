#!/usr/bin/env bash
# From the repository root, with the parent benchmark's toolchain and CPU 4.
set -euo pipefail
bench=$(realpath examples/bench-jni-storage)
mkdir "$1"
out=$(realpath "$1")
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
unset CARGO_TARGET_DIR

build() {
    local dest=$1 revision=$2 lock=$3
    mkdir -p "$dest"
    git archive "$revision" | tar -C "$dest" -xf -
    cp "$bench/$lock.lock.snapshot" "$dest/Cargo.lock"
    (cd "$dest" && cargo build --locked --offline --release -p perftest-kotlin)
}

compare() {
    python3 "$bench/measure.py" "$1"
    python3 "$bench/summarize.py" "$1/results.csv"
    python3 "$bench/summarize.py" --late "$1/results.csv"
}

# Use the shipped declarations on every develop revision.
build "$out/original/A" 5e149f869710dfb71162c5af854c20e3ccb44cef A
build "$out/original/B" 2be4ac8cb850c9357b3025b1a9ae425d3f0ba2c0 B
bash "$bench/compile.sh" "$out/original"
compare "$out/original"

compare_revision() {
    local name=$1 revision=$2
    build "$out/$name/B" "$revision" B
    # Compile a separate copy of the baseline and check jar identity.
    cp -a "$out/original/A" "$out/$name/A"
    bash "$bench/compile.sh" "$out/$name"
    cmp "$out/original/A/bench.jar" "$out/$name/A/bench.jar"
    cmp "$out/original/B/bench.jar" "$out/$name/B/bench.jar"
    compare "$out/$name"
    mkdir "$out/$name-direct"
    ln -s ../original/B "$out/$name-direct/A"
    ln -s "../$name/B" "$out/$name-direct/B"
    compare "$out/$name-direct"
}
compare_revision deferred fa6f5d516fffc75f50daf62c5f31d8c80c9b6a5b
compare_revision guarded 8e23af62d5ca47cadb6ad2bc7e0674585b831372

# Separate diagnostic with the same native libraries. Vary only the stored rows.
probe="$out/probe"
for side in A B; do
    src="$out/original/$side"
    dest="$probe/$side"
    mkdir -p "$dest/target/release"
    cp "$src/target/release/libperftest_kotlin.so" "$dest/target/release/"
    sed '/private fun timeCalls/,$d' "$src/Bench.kt" > "$dest/Rows.kt"
    cat "$bench/item/Rows.kt" >> "$dest/Rows.kt"
    if [[ $side == A ]]; then
        generated="$src/examples/perftest-kotlin/kotlin/generated"
    else
        generated=("$src"/target/release/build/perftest-kotlin-*/out/kotlin)
    fi
    "${KOTLINC:-kotlinc}" "$generated" \
        "$src/examples/perftest-kotlin/kotlin/io/prebindgen/perftest/NativeLibrary.kt" \
        "$dest/Rows.kt" -include-runtime -d "$dest/bench.jar"
done
mkdir -p "$probe"/{C,D}/target/release
cp "$probe/B/bench.jar" "$probe/C/"
cp "$out/deferred/B/target/release/libperftest_kotlin.so" "$probe/C/target/release/"
cp "$probe/B/bench.jar" "$probe/D/"
cp "$out/guarded/B/target/release/libperftest_kotlin.so" "$probe/D/target/release/"
sha256sum "$probe"/{A,B,C,D}/{bench.jar,target/release/libperftest_kotlin.so}
python3 "$bench/item/rows.py" "$probe" AB
python3 "$bench/item/rows.py" "$probe" BC
python3 "$bench/item/rows.py" "$probe" BD

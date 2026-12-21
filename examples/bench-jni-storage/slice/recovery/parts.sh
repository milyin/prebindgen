#!/usr/bin/env bash
# Diagnostic only. Do not reuse the instrumented build for storage timing.
set -euo pipefail
bench=examples/bench-jni-storage
mkdir -p "$(dirname "$1")"
mkdir "$1"
out=$(realpath "$1")
git archive "${2:-4be38bb7b77e1fcd0c1acedf3fa806ae992315e7}" | tar -x -C "$out"
cp "$bench/B.lock.snapshot" "$out/Cargo.lock"
python3 "$bench/slice/recovery/probe.py" "$out"
cd "$out"
unset CARGO_TARGET_DIR
export CARGO_INCREMENTAL=0 JAVA_OPTS="-Xms128m -Xmx1g"
cargo build --locked --offline --release -p perftest-kotlin
project=examples/perftest-kotlin
generated=(target/release/build/perftest-kotlin-*/out)
diff -qr "$project/generated" "$generated"
"${KOTLINC:-kotlinc}" "$generated/kotlin" \
    "$project/kotlin/io/prebindgen/perftest/NativeLibrary.kt" "$project/Probe.kt" \
    -include-runtime -d probe.jar
sha256sum probe.jar target/release/libperftest_kotlin.so
jvm=(taskset -c 4 java -Xms256m -Xmx256m -XX:+UseG1GC -XX:ActiveProcessorCount=2 -Xbatch -Djava.library.path=target/release)
"${jvm[@]}" -Xcheck:jni -jar probe.jar check >/dev/null
echo 'round,part,ns1,ns2,ns3,ns4,ns5,ns6,ns7,ns8,ns9' > parts.csv
parts=(snapshot pack transfer decode send full)
for r in {0..5}; do
    for i in {0..5}; do
        part=${parts[(r+i)%6]}
        samples=$("${jvm[@]}" -jar probe.jar "$part" | paste -sd,)
        echo "$r,$part,$samples" >> parts.csv
    done
done

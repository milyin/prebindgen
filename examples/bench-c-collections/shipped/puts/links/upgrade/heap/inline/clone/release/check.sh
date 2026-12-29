#!/usr/bin/env bash
# Run from the repository root after build.sh and the linked code inspection.
set -euo pipefail
out=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
bench=$(realpath examples/bench-jni-storage)
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"

# Reuse the caller phase of the integrated Clone harness unchanged. It
# compiles A and B, copies B's timed jars to D and checks all three builds.
(
    here=$(realpath "$here/..")
    sed -n '/^# Use the slice-isolation jar/,$p' "$here/jni/prepare.sh" > "$out/callers.sh"
    source "$out/callers.sh"
)
cd "$out"
cmp "$here/../jni/layout.csv" layout.csv
grep -E '  [ABD]/(Bench.kt|Writes.kt|Reuse.kt|Cargo.lock|dependencies.txt|bench.jar|writes.jar)$' \
    "$here/../jni/sha256.txt" | sha256sum -c -
cp D/smoke.jar B/
(
    cd B
    java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
        -jar smoke.jar 2>&1 | tee smoke.log
    grep -Fxq 'STORAGE OK' smoke.log
    for id in 0 1; do grep -Fq "expected labelled failure $id" smoke.log; done
    if grep -i warning smoke.log; then exit 1; fi
)
# Keep the success markers and expected exception messages without stack paths.
grep -HE '^(RECOVERY|SNAPSHOTS|REUSE|STORAGE) OK$|expected labelled failure [01]$' \
    {A,B,D}/{recovery,snapshots,reuse}.log {B,D}/smoke.log > checks.txt
sha256sum {A,B,D}/{target/release/libperftest_c.so,Recovery.kt,Snapshots.kt} \
    A/examples/{perftest-flat/src/lib.rs,perftest-kotlin/src/generated_bindings.rs,perftest-c/generated/perftest.rs,perftest-c/include/perftest.h} \
    {B,D}/examples/{perftest-kotlin/generated/bindings.rs,perftest-c/generated/labelled.{h,rs}} \
    B/smoke.jar D/Smoke.kt pins entries.txt layout.csv checks.txt >> sha256.txt
sha256sum -c sha256.txt

#!/usr/bin/env bash
# Run from the repository root on the three fresh release/build.sh builds.
set -euo pipefail
out=$(realpath "$1")
here=$(realpath "$(dirname "$0")")
release="$here/../release"
bench=examples/bench-jni-storage
export TMPDIR="$out/tmp" JAVA_OPTS="-Xms128m -Xmx1g -Djava.io.tmpdir=$out/tmp"

python3 -B "$release/linked.py" "$out" > "$out/entries.txt"
diff -u "$release/entries.txt" "$out/entries.txt"
bash "$release/check.sh" "$out"
diff -u "$release/checks.txt" "$out/checks.txt"

# Leave the mixed jars untouched. Reuse the same compiler, imports, helpers
# and generated bindings for a second entry point with its own checked mode.
mkdir "$out/get"
cp "$bench/compile.sh" "$out/get/"
sed '/^private fun timeCalls()/,$d' "$bench/Bench.kt" > "$out/get/Bench.kt"
cp "$here/Get.kt" "$out/get/"
cat "$out/get/Get.kt" >> "$out/get/Bench.kt"
cd "$out"
for build in A B D; do
    mkdir "get/$build"
    ln -s "../../$build/target" "get/$build/target"
    ln -s "../../$build/examples" "get/$build/examples"
done
bash get/compile.sh get
cp get/B/{Bench.kt,bench.jar} get/D/
for build in A B D; do
    (
        cd "get/$build"
        java -Xcheck:jni -Xms256m -Xmx256m -Djava.library.path=target/release \
            -jar bench.jar check 2>&1 | tee check.log
        diff -u <(echo OK) check.log
    )
done
grep -HFx OK get/{A,B,D}/check.log > get/checks.txt
sha256sum get/{Get.kt,checks.txt} get/{A,B,D}/{Bench.kt,bench.jar} >> sha256.txt
sha256sum -c sha256.txt

#!/usr/bin/env bash
# Keep the existing symbol and GOT inspection, selecting these three builds.
set -euo pipefail
tool=examples/bench-jni-storage/getters/isolation/hints/entries.py
sed -e 's/("A", "B", "S", "V", "D")/("A", "B", "D")/' \
    -e 's/("B", "S", "V")/("B",)/' "$tool" | python3 -B - "$1"
for side in B D; do
    lib="$1/$side/target/release/libperftest_kotlin.so"
    read -r address entry < <(nm "$lib" | awk '/ T .*_1labelled_1storage_1put_1slice_/ {print $1, $3}')
    echo "$side calls at +0x68b"
    pc=$(printf '%x' "$((16#$address + 0x68b))")
    objdump -dw --disassemble="$entry" "$lib" | grep -E "^[[:space:]]*$pc:.*call"
done

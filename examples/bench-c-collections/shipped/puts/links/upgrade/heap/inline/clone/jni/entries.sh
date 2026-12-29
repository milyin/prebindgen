#!/usr/bin/env bash
# Extend the existing direct-call and GOT inspection to the explicit row clone.
set -euo pipefail
tool=examples/bench-jni-storage/getters/isolation/hints/entries.py
sed -e 's/("A", "B", "S", "V", "D")/("A", "B", "D")/' \
    -e 's/("B", "S", "V")/("B",)/' \
    -e '/selected\[addr\] = "Vec.clone"/a\        elif name == "<perftest_flat::labelled_storage::LabelledPayload as core::clone::Clone>::clone":\n            selected[addr] = "row.clone"\n        elif name == "<alloc::string::String as core::clone::Clone>::clone":\n            selected[addr] = "String.clone"' \
    "$tool" | python3 -B - "$1"

# Show the two call sites and vector loop on the measured x86-64 code shape.
lib="$1/D/target/release/libperftest_kotlin.so"
symbols=$(nm -SC "$lib")
get=$(awk '/ T .*_1labelled_1storage_1get_1[0-9a-f]+$/ {print $1}' <<<"$symbols")
vec=$(awk '/ t <alloc::vec::Vec<T,A> as core::clone::Clone>::clone$/ {print $1}' <<<"$symbols")
row=$(awk '/ t <perftest_flat::labelled_storage::LabelledPayload as core::clone::Clone>::clone$/ {print $1}' <<<"$symbols")
slot=$(readelf -rW "$lib" | awk -v row="$(printf %x "0x$row")" '$3 == "R_X86_64_RELATIVE" && $4 == row {print $1}')
printf '\nD row.clone slot %x -> %x\n' "0x$slot" "0x$row"
for range in "$((16#$get+0x39)) $((16#$get+0x53))" "$((16#$vec+0x80)) $((16#$vec+0xbf))"; do
    read -r start stop <<<"$range"
    body=$(objdump -dC --no-show-raw-insn --start-address="$start" --stop-address="$stop" "$lib" |
        sed -n '/^ *[[:xdigit:]]\+:/p')
    grep -Eq "call .*# $(printf %x "0x$slot") " <<<"$body"
    echo "$body"
done

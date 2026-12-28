#!/usr/bin/env bash
# Run after getters/prepare.sh DIR --isolation with CPUs 4 and 0 free.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../..")
cd "$1"
sha256sum -c sha256.txt
diff -u "$bench/getters/layout.csv" layout.csv
cmp B/bench.jar D/bench.jar
for side in A B D; do
    echo "$side"
    lib="$side/target/release/libperftest_kotlin.so"
    if [[ $side == A ]]; then
        names=(storageGetVec storagePutByTake)
    else
        names=(call_1labelled_1storage_1get_1vec call_1labelled_1storage_1put_1by_1take)
    fi
    for name in "${names[@]}"; do
        nm -SC "$lib" | grep -E " T .*JNINative_${name}(_1[0-9a-f]+)?$"
    done
done > entries.txt
cat entries.txt

source "$bench/getters/isolation/compare.sh"

if [[ ${2:-} != --isolated ]]; then
    compare direct mixed
    sha256sum -c sha256.txt
fi
for pair in direct release; do
    for mode in vector take; do
        compare "$pair" "$mode"
        sha256sum -c sha256.txt
    done
done

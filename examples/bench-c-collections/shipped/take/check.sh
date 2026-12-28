#!/usr/bin/env bash
# Additional shipped-client smoke checks after transfers.py --build.
set -euo pipefail
out=$(realpath "$1")
flags=(-std=gnu11 -O3 -fno-plt)
link=(-lperftest_c '-Wl,-rpath,$ORIGIN')
(
    cd "$out/legacy"
    c=../callbacks/legacy/source/examples/perftest-c
    cc "${flags[@]}" "$c/c/perftest.c" -I"$c/include" -L. "${link[@]}" -o original
    # The old benchmark overwrites a pre-loop label. Only smoke-test it.
    PERFTEST_N=1000 ./original >/dev/null
)
(
    cd "$out/callbacks/develop/source"
    c=examples/perftest-c
    headers=(target/release/build/perftest-c-*/out/labelled.h)
    generated=${headers[0]%/*}
    for file in "$c"/generated/*; do
        cmp "$file" "$generated/${file##*/}"
    done
    cc "${flags[@]}" -Wall -Wextra -Werror -DNDEBUG "$c/c/labelled_storage.c" \
        -I"$generated" -L"$out/develop" "${link[@]}" -o "$out/develop/shipped"
    "$out/develop/shipped"
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)

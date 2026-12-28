#!/usr/bin/env bash
# Add two forwarding exports only to disposable copies of the release sources.
set -euo pipefail
out=$(realpath "$1")
for side in develop candidate; do
    dest="$out/probe/$side"
    mkdir -p "$dest"
    (
        cd "$out/callbacks/$side/source"
        file=examples/perftest-c/src/lib.rs
        cp "$file" "$dest/original.rs"
        trap 'cp "$dest/original.rs" "$file"' EXIT
        cat >> "$file" <<'RS'

use perftest_flat::{LabelledStorage, LabelledPayload};
#[unsafe(no_mangle)]
pub extern "C" fn direct_read(s: &mut LabelledStorage, p: &LabelledPayload) {
    perftest_flat::labelled_storage_put_by_read(s, p);
}
#[unsafe(no_mangle)]
pub extern "C" fn direct_update(s: &mut LabelledStorage, p: &mut LabelledPayload) {
    perftest_flat::labelled_storage_put_by_read_and_update(s, p);
}
RS
        cargo build --locked --offline --release -p perftest-c \
            --config profile.release.build-override.opt-level=3
        cp target/release/libperftest_c.so "$dest"
    )
    cp "$out/$side/bindings.h" "$dest"
    for entry in generated direct; do
        flags=()
        if [[ $entry == direct ]]; then
            flags=(-Dlabelled_storage_put_by_read=direct_read
                   -Dlabelled_storage_put_by_read_and_update=direct_update)
        fi
        cc -std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror "${flags[@]}" \
            "$(dirname "$0")/../slots.c" -I"$dest" -L"$dest" -lperftest_c \
            -Wl,-rpath,'$ORIGIN' -ldl -o "$dest/$entry"
        "$dest/$entry" >/dev/null
    done
done

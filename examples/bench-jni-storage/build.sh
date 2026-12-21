#!/usr/bin/env bash
# Run from the repository root with a fresh destination.
set -euo pipefail
here=$(realpath "$(dirname "$0")")
mkdir -p "$1"
out=$(realpath "$1")
export CARGO_INCREMENTAL=0
unset CARGO_TARGET_DIR
for side in A B; do
    case $side in
        A) rev=5e149f869710dfb71162c5af854c20e3ccb44cef ;;
        B) rev=d3c244420de6af454639a20e293b825f29917dec ;;
    esac
    dest="$out/$side"
    mkdir "$dest"
    git archive "$rev" | tar -x -C "$dest"
    (
        cd "$dest"
        project=examples/perftest-kotlin
        cp "$here/$side.lock.snapshot" Cargo.lock
        if [[ $side == B ]]; then
            printf '\n' >> examples/perftest-flat/src/labelled_storage.rs
            cat "$here/callbacks.rs" >> examples/perftest-flat/src/labelled_storage.rs
            sed -i '/\.class(ptr_class!(LabelledStorage))/a\
                .class(ptr_class!(LabelledHandler))\
                .class(ptr_class!(LabelledVecHandler))\
                .fun(fun!(labelled_handler_new).name("payloadHandlerNew"))\
                .fun(fun!(labelled_vec_handler_new).name("payloadVecHandlerNew"))\
                .fun(fun!(labelled_storage_callback).name("storageCallback"))\
                .fun(fun!(labelled_storage_callback_vec).name("storageCallbackVec"))' "$project/build.rs"
        fi
        cargo build --locked --offline --release -p perftest-kotlin
    )
done

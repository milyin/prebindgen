#!/usr/bin/env bash
# Run after reads.py --build, outside the measurement windows.
set -euo pipefail
out=$(realpath "$1")
here=$(dirname "$(realpath "$0")")
flags=(-std=gnu11 -O3 -fno-plt)
link=(-lperftest_c '-Wl,-rpath,$ORIGIN')
(
    cd "$out/legacy"
    c=../callbacks/legacy/source/examples/perftest-c
    cc "${flags[@]}" "$c/c/perftest.c" -I"$c/include" -L. "${link[@]}" -o original
    PERFTEST_N=1000 ./original
)
(
    cd "$out/callbacks/develop/source"
    c=examples/perftest-c
    generated=(target/release/build/perftest-c-*/out/labelled.h)
    for file in "$c"/generated/*; do
        cmp "$file" "${generated[0]%/*}/${file##*/}"
    done
    cc "${flags[@]}" -Wall -Wextra -Werror -DNDEBUG "$c/c/labelled_storage.c" \
        -I"${generated[0]%/*}" -L"$out/develop" "${link[@]}" -o "$out/develop/shipped"
    "$out/develop/shipped"
    cargo test --release --config profile.release.build-override.opt-level=3 \
        --locked --offline --lib -p perftest-c
)

# Both seeded reads must stop on unexpected absence before accessing the slot.
export LC_ALL=C
for side in legacy develop; do
    cd "$out/$side"
    prefix=labelled_
    abi=()
    signature='uint8_t NAME(const labelled_storage *s, labelled_payload *p)'
    if [[ $side == legacy ]]; then
        prefix=
        abi=(-DLEGACY)
        signature='bool NAME(const storage_t *s, payload_t *p)'
    fi
    if cc "${flags[@]}" "${abi[@]}" -DNDEBUG -I. -c "$here/reads.c" -o disabled.o 2>disabled.log; then
        exit 1
    fi
    grep -q 'Slot reads and checks require assertions' disabled.log
    cat > absent.c <<'C'
#include "bindings.h"
#include <stdio.h>
#include <stdlib.h>

// Report the exact failed check without producing a core dump.
void __wrap___assert_fail(const char *expr, const char *file, unsigned line, const char *fn) {
    fprintf(stderr, "%s\n", expr);
    _Exit(77);
}
C
    wraps=(-Wl,--wrap=__assert_fail)
    for op in init uninit; do
        fn=${prefix}storage_get_into_$op
        echo "${signature/NAME/__wrap_$fn} { (void)s; (void)p; return 0; }" >> absent.c
        wraps+=("-Wl,--wrap=$fn")
    done
    cc "${flags[@]}" "${abi[@]}" -I. "$here/reads.c" absent.c "${wraps[@]}" \
        -L. "${link[@]}" -ldl -o absent
    for op in 0 1 2; do
        expected=fill
        if [[ $op == 0 ]]; then expected=replace; fi
        for label in 0 1; do
            status=0
            ./absent "$op" 1 "$label" 1 >absent.log 2>&1 || status=$?
            [[ $status == 77 ]]
            grep -Fxq "$expected(s, p)" absent.log
        done
    done
    echo "$side rejected disabled checks and stopped on all six forced absences"
done

#!/usr/bin/env bash
# Run after compare_reads.py --build, separately from the timing windows.
set -euo pipefail
out=$(realpath "$1")
here=$(dirname "$(realpath "$0")")
bash "$here/../check.sh" "$out"
cd "$out/callbacks/candidate/source"
python3 -B docs/test_migration.py
cargo test --release --config profile.release.build-override.opt-level=3 \
    --locked --offline --lib -p perftest-c
generated=(target/release/build/perftest-c-*/out/labelled.h)
include=$(realpath "${generated[0]%/*}")
c=examples/perftest-c
for file in "$c"/generated/*; do
    cmp "$file" "$include/${file##*/}"
done
dest=$out/candidate
flags=(-std=gnu11 -O3 -fno-plt -Wall -Wextra -Werror -I"$include" -L"$dest")
link=(-lperftest_c '-Wl,-rpath,$ORIGIN' -ldl)
cc "${flags[@]}" "$c/c/smoke.c" "${link[@]}" -o "$dest/smoke"
"$dest/smoke"
flags+=(-DNDEBUG)
cc "${flags[@]}" -I"$c/c" "$here/releases.c" "$here/../../../../storage/counter.c" \
    -Wl,--wrap=labelled_drop_payload "${link[@]}" -o "$dest/releases"
"$dest/releases"
cc "${flags[@]}" "$c/c/labelled_storage.c" "${link[@]}" -o "$dest/shipped"
"$dest/shipped"
cc "${flags[@]}" -fsanitize=address,undefined -fno-omit-frame-pointer \
    "$c/c/labelled_storage.c" "${link[@]}" -o "$dest/shipped-san"
ASAN_OPTIONS=detect_leaks=1 UBSAN_OPTIONS=halt_on_error=1 "$dest/shipped-san"
valgrind --leak-check=full --show-leak-kinds=all --errors-for-leak-kinds=all \
    --error-exitcode=9 "$dest/shipped"

# Fail each seeded vacant read in turn. Keep real empty-storage reads intact.
cat > "$dest/fail.c" <<'C'
#include "labelled.h"
#include <stdlib.h>
uint8_t __real_labelled_storage_get_into_uninit(const labelled_storage *, labelled_payload *);
uint8_t __wrap_labelled_storage_get_into_uninit(const labelled_storage *s, labelled_payload *p) {
    static int calls;
    if (++calls == atoi(getenv("FAIL_AT"))) return 0;
    return __real_labelled_storage_get_into_uninit(s, p);
}
void __wrap_abort(void) { _Exit(77); }
C
cc "${flags[@]}" "$c/c/labelled_storage.c" "$dest/fail.c" \
    -Wl,--wrap=labelled_storage_get_into_uninit -Wl,--wrap=abort "${link[@]}" -o "$dest/fail"
# Each of three fixtures begins with a genuine absence. Six more reads reuse one slot.
for call in 2 3 4 6 7 8 10 11 12 {13..18}; do
    status=0
    FAIL_AT=$call "$dest/fail" >"$dest/fail.log" 2>&1 || status=$?
    [[ $status == 77 ]]
    grep -Eq ': labelled_storage_get_into_uninit\(storage, &(vacant|fresh|slot)\) failed$' "$dest/fail.log"
done
echo "Shipped client stopped on all 15 forced absences"

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
bench=../../../../../../../../bench-jni-storage
echo '# Isolated and mixed Kotlin calls with the writer hint'
echo
echo 'The right side is always the hinted build. Positive means slower with the hint.'
names=(B-slice B-mixed A-slice A-mixed)
for file in ?-*-[0-9]*-load.csv; do
    if [[ -f $file ]]; then names+=("${file%-load.csv}"); fi
done
for name in "${names[@]}"; do
    label=develop
    if [[ $name == A-* ]]; then label=0.5.1; fi
    mode=${name#*-}
    flags=()
    if [[ $mode == slice* ]]; then flags+=(--slice-only); fi
    if [[ $mode == *-* ]]; then mode="${mode%%-*} (excluded attempt ${mode##*-})"; fi
    for batches in 1–9 3–9; do
        if [[ $batches == 3–9 ]]; then flags+=(--late); fi
        printf '\n## [%s to hint, %s](%s.csv) · batches %s\n\n' "$label" "$mode" "$name" "$batches"
        python3 -B "$bench/summarize.py" "${flags[@]}" "$name.csv"
    done
done
python3 -B "$bench/getters/isolation/host.py" "${names[@]}"

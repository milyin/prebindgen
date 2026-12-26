#!/usr/bin/env bash
# Replay the saved samples with the project's estimators.
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
cat <<'TEXT'
# Integrated JNI storage results

[Methods, interpretation and hashes](README.md)

Times are ns per public call. Positive changes mean the integrated build
took longer. Brackets give the sign interval. The two order columns split
changes by launch order. Repeat columns show the median (maximum) absolute
percent change for two launches of the same build within a round.

TEXT
for pair in baseline direct; do
    if [[ $pair == baseline ]]; then control=0.5.1; else control="pre-fix develop"; fi
    echo "## Integrated vs $control"
    echo
    echo "[Raw batches and launch order]($pair.csv) · A is $control and B is integrated."
    echo
    python3 ../summarize.py "$pair.csv"
    echo
    echo "### Batches 3–9 against $control"
    echo
    python3 ../summarize.py --late "$pair.csv"
    echo
done
cat <<'TEXT'
## Separate write and scalar controls

[Raw batches and launch order](controls.csv) · Here A is 0.5.1,
B is pre-fix develop and D is integrated. The two comparisons share
the same integrated launches. Read denotes shared row input.
TEXT
python3 ../take/controls.py --matched controls.csv
echo
echo '## Shared scalar alone'
echo
echo '[Raw batches and launch order](shared.csv) · B is pre-fix develop and D is integrated.'
echo
python3 ../take/shared.py shared.csv

#!/usr/bin/env bash
# Each comparison adds hints to the control, except the release comparison.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../../..")
source "$bench/getters/isolation/compare.sh"
cd "$1"
shift
if (( $# == 0 )); then set -- SD VD BD BS BV AD; fi
sha256sum -c sha256.txt
for pair in "$@"; do
    mkdir "$pair"
    ln -s "../${pair:0:1}" "$pair/A"
    ln -s "../${pair:1:1}" "$pair/B"
    compare "$pair" mixed
    sha256sum -c sha256.txt
done

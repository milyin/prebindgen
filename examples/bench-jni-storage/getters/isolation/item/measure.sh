#!/usr/bin/env bash
# Run after getters/prepare.sh DIR --item and item/check.sh DIR.
set -euo pipefail
bench=$(realpath "$(dirname "$0")/../../..")
source "$bench/getters/isolation/compare.sh"
cd "$1"
shift
if (( $# == 0 )); then set -- direct-mixed direct-item release-mixed release-item; fi
sha256sum -c sha256.txt
for run in "$@"; do
    compare "${run%-*}" "${run##*-}"
    sha256sum -c sha256.txt
done

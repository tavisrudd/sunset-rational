#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
sha256sum -c SHA256SUMS
sha256sum -c units.sha256
sha256sum -c nonsquare.sha256
if [[ -n ${SUNSET_S_UNIT_INPUT:-} ]]; then
    bash unit_replay.sh "$SUNSET_S_UNIT_INPUT" | cmp - unit_results.txt
else
    bash unit_replay.sh | cmp - unit_results.txt
fi
scratch=$(mktemp -d)
trap 'rm -f "$scratch/generate" "$scratch/check" "$scratch/rows"; rmdir "$scratch"' EXIT
rustc --edition=2021 nonsquare.rs -o "$scratch/generate"
"$scratch/generate" > "$scratch/rows"
cmp "$scratch/rows" nonsquare.txt
rustc -O --edition=2021 nonsquare_check.rs -o "$scratch/check"
"$scratch/check"
echo 'Unit-equation and local computations matched the recorded certificates.'

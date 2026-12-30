#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export SOURCE_DATE_EPOCH=1798588800 FORCE_SOURCE_DATE=1 TZ=UTC
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT
python3 verification/check_manuscript.py
for pass in 1 2 3; do
    pdflatex -halt-on-error -interaction=nonstopmode -output-directory="$out" sunset-rational.tex > "$out/run" || { tail -12 "$out/run"; exit 1; }
done
if grep -E 'Warning:|Overfull|Underfull|undefined references' "$out/run"; then exit 1; fi
case "$1" in
    update) cp "$out/sunset-rational.pdf" . ;;
    check) cmp "$out/sunset-rational.pdf" sunset-rational.pdf ;;
    *) exit 2 ;;
esac

#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C
d=$(mktemp -d)
trap 'rm -f "$d"/{units.txt,rows,rows2,units,units_check,unit_filter,unit_filter_check,misses,summary,replay,reduced}; rmdir "$d"' EXIT
url=https://bmatschke.github.io/solving-classical-diophantine-equations/s-unit-equation/solutions_2_3_5_7_11_13_17_19_23_29_31.txt
if [[ -n ${1:-} ]]; then cp "$1" "$d/units.txt"; else curl -fsSL "$url" -o "$d/units.txt"; fi
echo "c774618a5ff9134393a93bacb04f5f547d2f1172ae192fcc7c52021e812e2390  $d/units.txt" | sha256sum -c --status
for src in units units_check unit_filter unit_filter_check; do
    rustc --edition=2021 -O -C overflow-checks=yes "$src.rs" -o "$d/$src"
done
cd "$d"
choom -n 1000 -- ./units units.txt >rows 2>summary
choom -n 1000 -- ./units_check units.txt >rows2
cmp rows rows2
choom -n 1000 -- ./unit_filter rows >misses 2>>summary
choom -n 1000 -- ./unit_filter_check rows2 >replay
cut -d' ' -f1-3 misses >reduced
cmp reduced replay
sha256sum units.txt rows
wc -lc units.txt rows
cat summary misses

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed root}")
out=$(realpath -m "${2:?new replay directory}")
fit=${3:?detached FIT digest}
mkdir "$out"
bash "$r/analysis/dispatch-wick.sh" "$r" "$out/results" "$fit"
cmp "$r/results/raw.sha256" "$out/results/raw.sha256"
bash "$r/grade/grade-wick.sh" "$r" "$out/results" "$out/grades" "$fit"
bash "$r/analysis/recount-wick.sh" "$r" "$out/results" "$out/recount"
for name in "$r/grades/"*.json; do cmp "$name" "$out/grades/$(basename "$name")"; done
cmp "$r/recount/recount.sha256" "$out/recount/recount.sha256"
echo 'All four independently reloaded writers, registered grades and separate physical trace readbacks reproduced byte for byte.'

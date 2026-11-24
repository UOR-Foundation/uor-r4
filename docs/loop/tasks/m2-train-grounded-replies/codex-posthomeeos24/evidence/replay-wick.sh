#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed run root}")
out=$(realpath -m "${2:?new replay directory}")
fit=${3:?detached FIT digest}
tok=${4:?pinned tokenizer}
mkdir "$out"
bash "$r/analysis/dispatch-wick.sh" "$r" "$out/results" "$fit"
cmp "$r/results/raw.sha256" "$out/results/raw.sha256"
bash "$r/grade/grade-wick.sh" "$r" "$out/results" "$out/grades" "$fit"
bash "$r/analysis/recount-wick.sh" "$r" "$out/results" "$out/recount" "$tok"
for name in "$r/grades"/*.json; do cmp "$name" "$out/grades/$(basename "$name")"; done
cmp "$r/recount/recount.sha256" "$out/recount/recount.sha256"
echo 'Independent process reload reproduced every raw arm, grade and reconstructed token/address comparison.'

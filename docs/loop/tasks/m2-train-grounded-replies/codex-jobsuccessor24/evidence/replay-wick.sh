#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?original run root}")
out=$(realpath -m "${2:?new replay directory}")
fit=${3:?detached FIT digest}
mkdir "$out"
bash "$r/analysis/dispatch-wick.sh" "$r" "$out/results" "$fit"
cmp "$r/results/raw.sha256" "$out/results/raw.sha256"
bash "$r/grade/grade-offline.sh" "$r" "$out/results" "$out/grades" "$fit"
cmp "$r/grades/SCORES.sha256" "$out/grades/SCORES.sha256"
bash "$r/analysis/recount-wick.sh" "$r" "$out/results" "$out/recount"
cmp "$r/recount/recount.sha256" "$out/recount/recount.sha256"
echo 'Four independently reloaded writers, registered grades, physical traces and counts reproduced byte for byte.'

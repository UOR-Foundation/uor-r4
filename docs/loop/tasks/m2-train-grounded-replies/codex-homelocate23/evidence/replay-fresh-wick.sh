#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed original}")
d=$(realpath -m "${2:?new sibling output}")
test "$(dirname "$r")" = "$(dirname "$d")"
mkdir "$d"
bash "$r/analysis/dispatch-wick.sh" "$d" "$r/grade/FIT.sha256"
for arm in prior supplied discovered job late; do
  cmp "$d/results/$arm.json" "$r/results/$arm.json"
done
mkdir "$d/grade"
bash "$r/grade/grade-wick.sh" "$r" "$d/results" "$d/grade"
cmp "$d/grade/joined.json" "$r/grade/results/joined.json"
cmp "$d/grade/summary.json" "$r/grade/results/summary.json"
cmp "$d/grade/READBACK.sha256" "$r/grade/results/READBACK.sha256"
echo 'All five raw streams, joined physical grades and aggregate grades reproduced byte for byte.'

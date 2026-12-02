#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run}")
dest=$(realpath -m "${2:?new replay directory}")
mkdir "$dest"
bash "$r/analysis/dispatch-wick.sh" "$r" "$dest/results"
for cohort in primary bridge; do
  [[ -f "$r/results/$cohort/raw.sha256" ]] || continue
  cmp "$r/results/$cohort/raw.sha256" "$dest/results/$cohort/raw.sha256"
  (cd "$dest/results/$cohort" && sha256sum --strict --quiet -c "$r/results/$cohort/raw.sha256")
done
bash "$r/grade/grade-wick.sh" "$r" "$dest/results" "$dest/grades"
(cd "$dest/grades" && sha256sum --strict --quiet -c "$r/grades/graded.sha256")
cmp "$r/grades/graded.sha256" "$dest/grades/graded.sha256"
echo 'All causal arms, ordinary text transcripts, per-row grades and summaries replayed byte for byte.'

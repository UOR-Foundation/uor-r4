#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}"); results=$(realpath "${2:?ordinary outputs}"); out=$(realpath -m "${3:?fresh grading directory}")
h="$r/ordinary/holdout"; panel="$r/ordinary/panel"; mkdir "$out"
for section in roles regress long; do
  jq -nef "$h/grade.jq" --slurpfile reference "$panel/$section/reference.json" \
    --slurpfile stock "$results/$section-stock/rows.jsonl" --slurpfile candidate "$results/$section-candidate/rows.jsonl" > "$out/$section.rows.json"
  jq -ef "$h/summarize.jq" "$out/$section.rows.json" > "$out/$section.summary.json"
done
(cd "$out" && sha256sum *.rows.json *.summary.json > graded.sha256)

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?archive root}")
out=$(realpath -m "${2:?new output directory}")
g="$r/grade"
c="$r/capture/v2/primary"
a="$r/results"
mkdir "$out"
(cd "$a" && sha256sum --strict --quiet -c raw.sha256)
(cd "$r/verification" && sha256sum --strict --quiet -c portable-inputs.sha256)
jq -e -L "$g" --slurpfile vocab "$g/finite/vocab.json" --slurpfile donor "$r/verification/donors.json" \
  --slurpfile blind "$c/blind.json" --slurpfile spans "$c/spans.json" --slurpfile first "$c/first-home.json" \
  --slurpfile pending "$c/pending.json" --slurpfile swapped "$c/pending-swapped.json" \
  --slurpfile previous "$a/predecessor.json" --slurpfile native "$a/native.json" \
  --slurpfile correct "$a/correct.json" --slurpfile control "$a/swapped.json" \
  -f "$g/grade.jq" "$c/reference.json" > "$out/rows.json"
jq -e -f "$g/summary.jq" "$out/rows.json" > "$out/summary.json"
(cd "$out" && sha256sum --strict --quiet -c "$r/grades/SCORES.sha256")
bash "$r/analysis/recount-wick.sh" "$r" "$a" "$out/recount" "$r/verification/tokenizer.json"
cmp "$r/recount/recount.sha256" "$out/recount/recount.sha256"
echo 'Reproduced the independently authored grader and separate token/address recount from the portable archive.'

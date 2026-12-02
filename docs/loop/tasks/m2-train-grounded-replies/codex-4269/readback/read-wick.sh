#!/usr/bin/env bash
set -euo pipefail
test "$#" -eq 4
root=$(realpath "$1")
arm=$2
cohort=$3
out=$(realpath -m "$4")
recipe=$(realpath "$(dirname "$0")")
panel="$root/panel/frozen-v2"
case "$arm" in stock|previous|native-all|native-left|native-right|ordered-all|ordered-left|ordered-right|permuted-all) ;; *) exit 2;; esac
case "$cohort" in held|regress|stops) ;; *) exit 2;; esac
case "$out" in "$root"/results-v1/independent/*) ;; *) exit 2;; esac
raw="$root/ordinary-v1/$arm/raw/$cohort"
grade="$root/ordinary-v1/$arm/grade/$cohort"
stock="$root/ordinary-v1/stock/grade/$cohort"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
(cd "$grade" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
(cd "$stock" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
test ! -s "$raw/failure-ids.txt"
artifact=$(awk 'NR==2 {print $1}' "$raw/dispatch.sha256")
codec=$(awk 'NR==3 {print $1}' "$raw/dispatch.sha256")
tokenizer=$(sed -n '5p' "$raw/args.txt")
test "$(sha256sum "$tokenizer" | cut -d' ' -f1)" = "$codec"
reference="$panel/$cohort/reference.json"
mkdir "$out"
# Reconstruct a deterministic sample from raw traces, with out-of-sample IDs
# excluded from both the raw and reference arrays by the same selector.
jq -en --slurpfile refs "$reference" '[$refs[0]|sort_by(.id)|.[:4][]|.id]' > "$out/sample-ids.json"
jq -ec --slurpfile sample "$out/sample-ids.json" '.id as $id | select($sample[0]|index($id))' \
  "$raw/rows.jsonl" > "$out/sample-raw.jsonl"
jq -ec --slurpfile sample "$out/sample-ids.json" 'map(.id as $id | select($sample[0]|index($id)))' \
  "$reference" > "$out/sample-reference.json"
jq -en -L "$panel/recipe" --arg group "$cohort" --arg artifact "$artifact" --arg codec "$codec" \
  --slurpfile reference "$out/sample-reference.json" --slurpfile raw "$out/sample-raw.jsonl" \
  -f "$panel/recipe/grade.jq" > "$out/sample-grade.json"
jq -en --slurpfile sample "$out/sample-grade.json" --slurpfile grade "$grade/rows.json" \
  'INDEX($grade[0][];.id) as $full | ($sample[0]|length)==4 and all($sample[0][];.==$full[.id])' \
  > "$out/sample-agrees.json"
jq -en --slurpfile refs "$out/sample-reference.json" --slurpfile raw "$out/sample-raw.jsonl" \
  --slurpfile grades "$out/sample-grade.json" -f "$recipe/raw-sample.jq" > "$out/sample-words.json"
jq -en --arg arm "$arm" --arg cohort "$cohort" --slurpfile refs "$reference" \
  --slurpfile grades "$grade/rows.json" --slurpfile stock "$stock/rows.json" \
  --slurpfile tokenizer "$tokenizer" -f "$recipe/recount.jq" > "$out/readback.json"
jq -e '.summary' "$out/readback.json" > "$out/summary.json"
sha256sum "$panel/freeze.sha256" "$raw/raw.sha256" "$raw/dispatch.sha256" "$grade/grade.sha256" \
  "$stock/grade.sha256" "$recipe/read-wick.sh" "$recipe/recount.jq" "$recipe/raw-sample.jq" > "$out/references.sha256"
(cd "$out" && sha256sum sample-ids.json sample-raw.jsonl sample-reference.json sample-grade.json \
  sample-agrees.json sample-words.json readback.json summary.json references.sha256 > readback.sha256)

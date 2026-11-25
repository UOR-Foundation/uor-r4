#!/usr/bin/env bash
set -euo pipefail
study=$(realpath "${1:?Wick study root}")
cohort=${2:?fresh, regress or historical}
arm=${3:?arm name}
raw=$(realpath "${4:?sealed raw directory}")
panel="$study/panel/frozen"
review="$study/review"
connector="$study/connector"
reference="$panel/$cohort/reference.json"
stamp="$cohort-$arm"

(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
test ! -s "$raw/replay-mismatches.txt"
cmp <(jq -r '.[].id' "$reference" | LC_ALL=C sort) \
    <(jq -r '.id' "$raw/rows.jsonl" | LC_ALL=C sort)
sha256sum "$panel/freeze.sha256" "$reference" "$raw/raw.sha256" "$raw/rows.jsonl" \
    "$review/recount.jq" "$review/summarize.jq" > "$review/$stamp-inputs.sha256"
jq -cne --slurpfile ref "$reference" -f "$review/recount.jq" \
    "$raw/rows.jsonl" > "$review/$stamp.jsonl"
jq -se -f "$review/summarize.jq" "$review/$stamp.jsonl" > "$review/$stamp-summary.json"
if [[ $cohort == fresh ]]; then
    jq -cne --argjson period 16 --slurpfile vocab "$connector/vocab.json" \
        --slurpfile ref "$reference" -f "$connector/trace.jq" \
        "$raw/rows.jsonl" > "$connector/$stamp.jsonl"
    jq -se -f "$connector/summarize.jq" "$connector/$stamp.jsonl" > "$connector/$stamp-summary.json"
fi

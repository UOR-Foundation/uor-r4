#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?sealed panel root}")
raw=$(realpath "${2:?raw abstention group}")
out=$(realpath -m "${3:?new grade output}")
native=${4:-}
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
test ! -s "$raw/replay-mismatches.txt"
mkdir "$out"
ref="$panel/abstain/reference.json"
sha256sum "$panel/freeze.sha256" "$ref" "$raw/raw.sha256" > "$out/inputs.sha256"
baseline=()
if [[ -n $native ]]; then
    native=$(realpath "$native")
    (cd "$native" && sha256sum --strict --quiet -c raw.sha256)
    test ! -s "$native/replay-mismatches.txt"
    sha256sum "$native/raw.sha256" >> "$out/inputs.sha256"
    baseline=(--slurpfile baseline "$native/rows.jsonl")
else
    baseline=(--argjson baseline '[]')
fi
jq -en --argjson emit_summary false --slurpfile reference "$ref" \
   --slurpfile raw "$raw/rows.jsonl" "${baseline[@]}" -f "$recipe/abstain.jq" > "$out/rows.json"
jq -en --argjson emit_summary true --argjson reference '[]' --argjson baseline '[]' \
   --slurpfile raw "$out/rows.json" -f "$recipe/abstain.jq" > "$out/summary.json"
(cd "$out" && sha256sum inputs.sha256 rows.json summary.json > grade.sha256)

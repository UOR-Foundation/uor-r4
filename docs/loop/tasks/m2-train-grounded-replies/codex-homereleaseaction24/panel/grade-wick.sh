#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?sealed panel root}")
setname=${2:?fresh, regress or historical}
raw=$(realpath "${3:?raw arm output}")
out=$(realpath -m "${4:?new grade output}")
baseline=${5:-}
case "$setname" in fresh|regress|historical) ;; *) exit 2 ;; esac
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
test ! -s "$raw/replay-mismatches.txt"
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")
reference="$panel/$setname/reference.json"
mkdir "$out"
sha256sum "$panel/freeze.sha256" "$raw/raw.sha256" "$reference" > "$out/inputs.sha256"
jq -en --argjson test false --slurpfile reference "$reference" --slurpfile raw "$raw/rows.jsonl" \
    --slurpfile codec "${fixed[2]}" -f "$recipe/grade.jq" > "$out/rows.json"
jq -ef "$recipe/summarize.jq" "$out/rows.json" > "$out/summary.json"
if [[ -n "$baseline" ]]; then
    sha256sum "$baseline" >> "$out/inputs.sha256"
    jq -e --slurpfile baseline "$baseline" -f "$recipe/compare.jq" "$out/rows.json" > "$out/comparison.json"
fi
(cd "$out" && sha256sum -- ./* > grade.sha256)

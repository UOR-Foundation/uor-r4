#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
before=$(realpath "${1:?first sealed grade directory}")
after=$(realpath "${2:?second sealed grade directory}")
out=$(realpath -m "${3:?new comparison directory}")
(cd "$before" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
(cd "$after" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
mkdir "$out"
jq -en --slurpfile before "$before/rows.json" --slurpfile after "$after/rows.json" \
    -f "$recipe/compare.jq" > "$out/combined.json"
jq -e '.rows' "$out/combined.json" > "$out/rows.json"
jq -e 'del(.rows)' "$out/combined.json" > "$out/summary.json"
sha256sum "$before/grade.sha256" "$after/grade.sha256" "$recipe/compare.jq" > "$out/references.sha256"
(cd "$out" && sha256sum combined.json rows.json summary.json references.sha256 > compare.sha256)

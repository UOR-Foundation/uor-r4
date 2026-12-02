#!/usr/bin/env bash
set -euo pipefail
umask 077

controls=$(realpath "${1:?sealed spent model controls}")
output=$(realpath -m "${2:?new audit-control subdirectory}")
cases=$(realpath "${3:?spent case registry}")
recipe=$(realpath "$(dirname "$0")")
(cd "$controls" && sha256sum --strict --quiet -c preflight.sha256)
mkdir "$output"
while IFS=$'\t' read -r label group id action; do
    input="$controls/$label"
    jq -ne --arg action "$action" --slurpfile reference "$input/reference.json" \
        --slurpfile signed "$input/signed.json" -L "$recipe" -f "$recipe/spent.jq" \
        "$input/"*.trace.json > "$output/$label.json"
done < "$cases"
sha256sum "$controls/preflight.sha256" "$cases" "$recipe"/{spent.jq,spent-wick.sh,raw.jq,events.jq} > "$output/input.sha256"
(cd "$output" && sha256sum input.sha256 *.json > spent-audit.sha256)

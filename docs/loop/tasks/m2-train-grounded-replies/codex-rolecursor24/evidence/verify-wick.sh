#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?new output directory}")
helpers=$(realpath "$(dirname "$0")")
test -s "$r/raw/end.utc"
test "$(cat "$r/comparison/count.txt")" -eq 208
mkdir "$out"
cd "$out"
for group in roles long regress; do
    grades="$r/grades/$group/rows.json"
    (cd "$r/grades/$group" && sha256sum --strict --quiet -c grade.sha256)
    for run in baseline role cursor combined; do
        case "$run" in
            role|cursor) label="${run}_only" ;;
            *) label="$run" ;;
        esac
        jq -e --arg arm "$label" --slurpfile audit "$r/recount/$group-$run.json" \
            -f "$helpers/verify-counts.jq" "$grades" > "$group-$run.agreement.json"
    done
    jq -ce -f "$helpers/readout.jq" "$grades" > "$group-cases.jsonl"
done
jq -es 'map(.matching)|add|select(.==832)' ./*.agreement.json > agreement-count.txt
sha256sum ./*.agreement.json ./*-cases.jsonl agreement-count.txt > rows.sha256

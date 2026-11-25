#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?frozen panel}")
raw=$(realpath "${2:?directory of arm/cohort captures}")
out=$(realpath -m "${3:?new result directory}")
mkdir "$out"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
for cohort in held role-order regress stops prior; do
    for arm in stock token joint; do
        capture="$raw/$arm/$cohort"
        prefix="$out/$cohort.$arm"
        (cd "$capture" && sha256sum --strict --quiet -c raw.sha256)
        jq -nc --slurpfile refs "$panel/$cohort/reference.json" -f "$recipe/readback.jq" \
            "$capture/rows.jsonl" > "$prefix.rows.jsonl"
        cmp <(LC_ALL=C sort "$panel/$cohort/runtime-ids.txt") \
            <(jq -r .id "$prefix.rows.jsonl" | LC_ALL=C sort -u)
        test "$(wc -l < "$prefix.rows.jsonl")" -eq "$(wc -l < "$panel/$cohort/runtime-ids.txt")"
        jq -s -f "$recipe/summary.jq" "$prefix.rows.jsonl" > "$prefix.summary.json"
    done
    jq -n --slurpfile stock "$out/$cohort.stock.rows.jsonl" \
        --slurpfile token "$out/$cohort.token.rows.jsonl" --slurpfile joint "$out/$cohort.joint.rows.jsonl" \
        -f "$recipe/compare.jq" > "$out/$cohort.contrasts.json"
done
(cd "$out" && sha256sum *.json *.jsonl > readback.sha256)

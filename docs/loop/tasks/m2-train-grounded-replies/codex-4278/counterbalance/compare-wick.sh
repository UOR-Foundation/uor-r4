#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
on_wick
original=$(realpath "${1:?measured original panel}")
complement=$(realpath "${2:?measured complement panel}")
original_ordinary=$(realpath "${3:?original native and supplied grades}")
original_learned=$(realpath "${4:?original assembled grades}")
complement_grade=$(realpath "${5:?complement grades}")
out=$(realpath -m "${6:?new comparison directory}")
[[ $out == "$study"/counterbalance-comparison-* && ! -e $out ]]
for item in "$original" "$complement" "$original_ordinary" "$original_learned" "$complement_grade"; do
    (cd "$item" && sha256sum --strict --quiet -c SHA256SUMS)
done
mkdir "$out"
args=(--slurpfile original_refs "$original/natural/reference.json"
    --slurpfile complement_refs "$complement/natural/reference.json")
for arm in native correct learned; do
    baseline=$original_ordinary
    if [[ $arm == learned ]]; then baseline=$original_learned; fi
    grades=(--slurpfile original "$baseline/$arm/natural.json"
        --slurpfile complement "$complement_grade/$arm/natural.json")
    jq -ne -L "$here" "${args[@]}" "${grades[@]}" --arg arm "$arm" -f "$here/directions.jq" > "$out/$arm.json"
done
jq -se . "$out/"{native,correct,learned}.json > "$out/comparison.json"
authority=("$0" "$here/factors.jq" "$here/directions.jq" "$original/SHA256SUMS" "$complement/SHA256SUMS"
    "$original_ordinary/SHA256SUMS" "$original_learned/SHA256SUMS" "$complement_grade/SHA256SUMS")
sha256sum "${authority[@]}" > "$out/inputs.sha256"
(
    cd "$out"
    sha256sum ./* > SHA256SUMS.new
    mv SHA256SUMS.new SHA256SUMS
)

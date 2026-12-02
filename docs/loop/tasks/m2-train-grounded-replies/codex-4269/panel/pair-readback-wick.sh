#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
a=$(realpath "${1:?first sealed grade}")
b=$(realpath "${2:?second sealed grade}")
arm_a=${3:?first arm name}
arm_b=${4:?second arm name}
out=$(realpath -m "${5:?new readback directory}")
case "$#" in 5|6) ;; *) exit 2 ;; esac
stock_args=(--argjson stock '[]')
if [[ $# == 6 ]]; then
    stock=$(realpath "${6:?signed stock grade}")
    (cd "$stock" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
    stock_args=(--slurpfile stock "$stock/rows.json")
fi
(cd "$a" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
(cd "$b" && sha256sum --strict --quiet -c grade.sha256 references.sha256)
mkdir "$out"
jq -en --arg arm_a "$arm_a" --arg arm_b "$arm_b" \
    --slurpfile a "$a/rows.json" --slurpfile b "$b/rows.json" "${stock_args[@]}" \
    -f "$recipe/pair-readback.jq" > "$out/cases.json"
jq '{enrolled,arm_a,arm_b,stock_matched,all_members,paired_summary}' "$out/cases.json" > "$out/summary.json"
sha256sum "$a/grade.sha256" "$b/grade.sha256" "$recipe/pair-readback.jq" > "$out/references.sha256"
if [[ ${stock:-} ]]; then
    sha256sum "$stock/grade.sha256" >> "$out/references.sha256"
fi
(cd "$out" && sha256sum cases.json summary.json references.sha256 > readback.sha256)

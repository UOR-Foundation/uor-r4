#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run}");base=$(cd "$(dirname "$0")" && pwd)
o=$(realpath -m "${2:?fresh output}");mkdir "$o";cd "$o"
case "${3:-both}" in primary|bridge) cohorts=("$3");; both) cohorts=(primary bridge);; *) exit 2;;esac
receipts=()
for cohort in "${cohorts[@]}";do
    c="$r/capture";if [[ $cohort == bridge ]];then c="$c/bridge";fi
    results="$r/results/$cohort"
    receipts+=("$results/raw.sha256")
    (cd "$results" && sha256sum --strict --quiet -c raw.sha256)
    (cd "$c" && sha256sum --strict --quiet -c packets.sha256)
    for arm in ss si is ii;do
        jq -ef "$base/recount.jq" --slurpfile raw "$results/$arm.json" --slurpfile blind "$c/blind.json" "$c/reference.json" > "$cohort-$arm.json"
    done
done
sha256sum *.json "$base/recount.jq" "$base/recount-wick.sh" "${receipts[@]}" > recount.sha256

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run}")
out=$(realpath -m "${2:?new diagnosis directory}")
mkdir "$out"
jq -ce --slurpfile s "$r/results/sensitivity/drop-exact.json" --slurpfile normal "$r/results/statement/candidate.json" \
    --slurpfile weakgrade "$r/results/sensitivity/drop-exact.rows.json" --slurpfile fullgrade "$r/grades/statement/candidate.rows.json" \
    -f "$r/analysis/sensitivity-check.jq" "$r/capture/statement/reference.json" > "$out/control.json"
jq -ce -f "$r/analysis/claim-audit.jq" "$r/results/sensitivity/drop-exact.rows.json" > "$out/claims.json"
(cd "$out" && sha256sum *.json > diagnosis.sha256)

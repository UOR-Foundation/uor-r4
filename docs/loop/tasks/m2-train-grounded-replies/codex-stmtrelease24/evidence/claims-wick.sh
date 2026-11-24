#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
g=$(realpath "${2:?grades}")
out=$(realpath -m "${3:?new directory}")
mkdir "$out"
for f in "$g"/*.rows.json; do
  a=$(basename "$f" .rows.json)
  jq -ce -f "$r/analysis/claim-audit.jq" "$f" > "$out/$a.claims.json"
done
(cd "$out" && sha256sum *.json > audit.sha256)

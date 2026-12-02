#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd); cd "$r/recount"
pieces="$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json"
echo "f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02  $pieces" | sha256sum --strict -c -
jq -L "$e" --slurpfile primary "$r/capture/primary-addresses.jsonl" --slurpfile conditions "$r/capture/conditions.json" \
   --slurpfile correct "$r/capture/correct-addresses.jsonl" --slurpfile wrong "$r/capture/wrong-addresses.jsonl" \
   --slurpfile pieces "$pieces" -f "$e/coordinates.jq" "$r/results/unique.json" > coordinates.json
jq -f "$e/coordinate-summary.jq" coordinates.json > coordinate-summary.json
jq --slurpfile correct "$r/capture/correct-addresses.jsonl" --slurpfile wrong "$r/capture/wrong-addresses.jsonl" \
  -f "$e/foil.jq" "$r/capture/conditions.json" > foil.json
sha256sum coordinate-summary.json coordinates.json foil.json > coordinates.sha256
jq -s --slurpfile coord coordinates.json -f "$e/witness.jq" baseline.json unique.json correct.json wrong.json > witness.json
sha256sum witness.json >> coordinates.sha256
jq --slurpfile conditions "$r/capture/conditions.json" --slurpfile scores unique.json -f "$e/gate-source.jq" "$r/results/unique.json" > gate-source.json
sha256sum gate-source.json >> coordinates.sha256

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s -f "$r/analysis/addresses.jq" baseline.json auth.json wrong.json > addresses.json
jq --slurpfile pieces /mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/audit/token-pieces.json -f "$r/analysis/witness.jq" addresses.json > witness.json
jq -s --slurpfile grade "$r/grade/results/joined.json" -f "$r/analysis/cross-check.jq" baseline.json auth.json wrong.json > cross-check.json
jq -e '.disagreements==[]' cross-check.json
sha256sum *.jsonl counts.json trajectories.json path-*.json paired.json addresses.json witness.json cross-check.json > recount.sha256

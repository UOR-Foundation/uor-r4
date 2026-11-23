#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile conds "$r/capture/conditions.json" --slurpfile pieces /mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/audit/token-pieces.json -f "$r/analysis/witness.jq" supplied.json discovered.json job.json late.json > witness.json
sha256sum *.jsonl counts.json location.json raw-parity.check witness.json > recount.sha256

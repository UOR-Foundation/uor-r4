#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s -f "$r/analysis/cursors.jq" baseline.json auth.json wrong.json > cursors.json
jq -s --slurpfile grade "$r/grade/results/joined.json" -f "$r/analysis/cross-check.jq" baseline.json auth.json wrong.json > cross-check.json
jq -e '.disagreements==[]' cross-check.json >/dev/null
sha256sum counts.json cursors.json paired.json path-*.json cross-check.json *.jsonl > recount.sha256

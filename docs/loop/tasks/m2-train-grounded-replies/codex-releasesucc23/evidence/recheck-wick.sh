#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s --slurpfile graded "$r/grade/joined.json" -f "$r/analysis/cross-check.jq" baseline.json block.json handoff.json both.json wrong.json address.json > cross-check.json
jq -e '.disagreements==[]' cross-check.json >/dev/null
sha256sum *.jsonl summary.json cross-check.json residual.json transitions.json path-*.json > recount.sha256

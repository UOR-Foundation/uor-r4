#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s -f "$r/analysis/trajectory.jq" baseline.json auth.json wrong.json > trajectories.json
sha256sum counts.json trajectories.json *.jsonl > recount.sha256

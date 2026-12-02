#!/usr/bin/env bash
set -eu -o pipefail
r=$(realpath "$1")
cd "$r/recount"
jq -s -f "$r/analysis/transitions.jq" baseline.json block.json handoff.json both.json wrong.json address.json > transitions.json
jq -f "$r/analysis/residual.jq" both.json > residual.json

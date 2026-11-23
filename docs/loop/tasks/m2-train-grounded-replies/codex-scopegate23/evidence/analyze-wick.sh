#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
bash "$e/recount-wick.sh" "$r"
cd "$r/recount"
jq -s -f "$e/case-examples.jq" baseline.json native.json allow.json block.json > case-examples.json
jq --slurpfile conditions "$r/capture/conditions.json" --slurpfile primary "$r/capture/primary-addresses.jsonl" \
   -f "$e/scope-receipts.jq" "$r/results/native.json" > scope-receipts.json
bash "$e/trajectory-wick.sh" "$r"
sha256sum scope-receipts.json case-examples.json trajectory.json > secondary.sha256

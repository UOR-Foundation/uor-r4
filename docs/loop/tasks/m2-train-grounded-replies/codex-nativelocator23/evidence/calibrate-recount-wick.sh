#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
p="$(dirname "$r")/20261123-codex-clause-span"
mkdir -p "$r/readback-calibration"
cd "$r/readback-calibration"
jq 'map({id,condition:"determinate",position:.location,pair_id:.location_pair})' "$p/capture/reference-final.json" > conditions.json
jq -c --arg arm positional --slurpfile refs "$p/capture/reference-final.json" --slurpfile conditions conditions.json \
  --slurpfile primary "$p/capture/pending-addresses.jsonl" --slurpfile other "$p/capture/neutral-addresses.jsonl" \
  -f "$e/read-row.jq" "$p/results/native.json" > previous.jsonl
jq -se 'length==1024 and ([.[]|select(.read!=null)]|length)==160 and ([.[]|select(.exact)]|length)==444' previous.jsonl > previous.check
# Separate synthetic conflict pair has no reply target. A valid or invalid forced control must be distinguishable.
jq -s '.[0] as $r | .+[($r+{id:"cal-a",condition:"conflict",intent:null,exact:null,pair:"conflict",location:"early"}),
  ($r+{id:"cal-b",condition:"conflict",intent:null,exact:null,pair:"conflict",location:"late"})]' previous.jsonl > mock.json
jq 'map(if .condition=="conflict" then .read=true else . end)' mock.json > mock-true.json
jq 'map(if .condition=="conflict" then .read=false else . end)' mock.json > mock-false.json
jq -s -f "$e/compare.jq" mock.json mock.json mock-true.json mock-false.json > correct-control.json
jq -e '.conflict.forced_distinct==2 and .determinate.content.all.exact==444' correct-control.json > accepted.check
jq -s -f "$e/compare.jq" mock.json mock.json mock-true.json mock-true.json > broken-control.json
jq -e '.conflict.forced_distinct==0 and .determinate.content.all.exact==444' broken-control.json > broken.check

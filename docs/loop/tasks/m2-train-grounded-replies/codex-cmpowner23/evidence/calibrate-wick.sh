#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd); prior=$(dirname "$r")/20261123-codex-predtuple
out=${2:-$r/readback-calibration}
mkdir "$out"
cd "$out"
jq -c --arg arm baseline --slurpfile refs "$prior/capture/reference-final.json" --slurpfile conditions "$prior/capture/conditions.json" \
  --slurpfile primary "$prior/capture/primary-addresses.jsonl" -f "$e/row.jq" "$prior/results/native.json" > native.jsonl
jq -se 'length==688 and (map(select(.exact==true))|length)==220 and
 (map(select(.cohort=="bound" and .applied==false))|length)==96' native.jsonl > native.check
jq -s . native.jsonl > native.json
for arm in owner supply both wrong owner_wrong; do ln -s native.json "$arm.json"; done
jq -s -f "$e/summary.jq" native.json owner.json supply.json both.json wrong.json owner_wrong.json > summary.json
jq -e 'all(.contrasts[];.movement==[{v:"same",n:576}] and .decisions==0)
 and (.separating|all(.[];if .carrier=="familiar" then .addressed_flip==32 else .addressed_flip==0 end))' summary.json > paired.check
jq -s -f "$e/action-sign.jq" native.json > action-sign.json
jq -e '[.[]|select(.carrier=="familiar")|.signed_in_order]|add==48' action-sign.json > sign.check

#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
prev="$(dirname "$r")/20261123-codex-cmpowner"
mkdir "$r/readback-calibration"
cd "$r/readback-calibration"
jq -c --arg arm correct --slurpfile refs "$prev/capture/reference-final.json" --slurpfile conditions "$prev/capture/conditions.json" \
  --slurpfile primary "$prev/capture/primary-addresses.jsonl" -f "$e/row.jq" "$prev/results/both.json" > previous.jsonl
jq -se 'length==752 and (map(select(.exact==true))|length)==292 and
 (map(select(.cohort=="bound" and .applied==false))|length)==288' previous.jsonl > previous.check
jq -en -L "$e" 'include "lexical"; lexical_candidates("If the opening section is opening at least one opening exactly") as $c |
 [$c[].value]==["opening","opening","opening","at_least","opening","exactly"] and
 ($c|map([.lo,.hi])|unique|length)==6 and
 lexical_candidates("reopening introductions leastways") == [] and
 (lexical_candidates("if the opening has at least exactly one")[-2:]|map(.value))==["at_least","exactly"]' > lexical.check
jq -en -L "$e" -f "$e/coordinate-calibration.jq" > coordinates.check
pieces="$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json"
jq -L "$e" --slurpfile pieces "$pieces" --slurpfile conditions "$prev/capture/conditions.json" \
  --slurpfile addresses "$prev/capture/wrong-addresses.jsonl" -f "$e/previous-addresses.jq" "$prev/results/both.json" > previous-addresses.json
jq -e '.rows==576 and .full_match==576 and .foil_hits==0' previous-addresses.json > previous-addresses.check

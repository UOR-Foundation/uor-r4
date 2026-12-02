#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
cd "$r/readback-calibration"
p="$(dirname "$r")/20261123-codex-native-locator"
jq 'map(. + {effective_decision:(if .condition=="determinate" then (.first_action=="repeat" or .second_action=="repeat") else null end),
 applicability:"APPLIES",scope_family:"previous",wording_set:"previous"})' "$p/capture/conditions.json" > historical-conditions.json
jq -c --arg arm native --slurpfile refs "$p/capture/reference-final.json" --slurpfile conditions historical-conditions.json \
   -f "$e/row.jq" "$p/results/content.json" > historical.jsonl
jq -se 'map(select(.condition=="determinate"))|length==1024 and (map(select(.exact))|length)==504 and (map(select(.read!=null and .read==.want))|length)==320' historical.jsonl > historical.check
# Keep a positive and a null action distinct even if fallback emits the same terminal byte.
jq -ns --slurpfile old historical.jsonl '
  $old[0] as $r|[($r+{id:"m",condition:"determinate",applies:"APPLIES",want:false,read:false,wording:"mock",pred_pair:"g",requested:"no-repeat"}),
  ($r+{id:"u",condition:"determinate",applies:"WITHHOLD",want:null,read:null,wording:"mock",pred_pair:"g",requested:"no-repeat"})]' > mock.json
jq 'map(.read=false)' mock.json > mock-permit.json
jq 'map(.read=null)' mock.json > mock-block.json
jq -s -f "$e/summary.jq" mock-block.json mock.json mock-permit.json mock-block.json > mock-grade.json
jq -e '.scoped[1].statistics.negative==1 and .scoped[1].statistics.abstained==1 and .scoped[2].statistics.consumed_on_unmet==0 and .scoped[3].statistics.consumed_on_unmet==1 and .correct_bit_disagreements==[]' mock-grade.json > polarity.check

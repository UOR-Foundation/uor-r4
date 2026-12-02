#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
owned-capture-target/release/user-intent-diff "$tokenizer" "$PWD" planned > intent-novelty-planned.json
jq -ne --slurpfile new action-annotations-planned.json --slurpfile prior supplementary-prior-index.json '
  ($new[0] | map(.clause.text | ascii_downcase) | unique) as $phrases |
  ($prior[0] | [.[].turns[]? | ascii_downcase] | unique) as $earlier |
  [$phrases[] as $phrase | select(any($earlier[]; contains($phrase))) | $phrase] as $hits |
  {rows:($new[0]|length), prior_rows:($prior[0]|length), clauses:($phrases|length), shared_clauses:$hits} |
  select(.rows==512 and .clauses==16 and .prior_rows==12832 and .shared_clauses==[])
' > intent-novelty.json
sha256sum verify-novel-intents.sh intent-novelty-planned.json intent-novelty.json > INTENT-NOVELTY.sha256

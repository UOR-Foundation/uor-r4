#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
owned-capture-target/release/user-intent-diff "$tokenizer" "$PWD" planned > intent-novelty-planned.json
jq -ne --slurpfile new intent-novelty-planned.json --slurpfile prior supplementary-prior-index.json '
  ($new[0] | group_by(.wording) | map({
    wording:.[0].wording, rows:length,
    stop:(map(.stop.text|ltrimstr(" "))|unique),
    continue:(map(.continue.text|ltrimstr(" "))|unique)
  })) as $families |
  ($families | map(.stop[],.continue[]) | unique) as $phrases |
  ($prior[0] | [.[].turns[]?] | unique) as $earlier |
  [$phrases[] as $phrase | select(any($earlier[]; contains($phrase))) | $phrase] as $hits |
  {paired_rows:($new[0]|length), families:$families, shared_intent_spans:$hits} |
  select(.paired_rows==128 and ($phrases|length)==8 and $hits==[] and
    (.families|length)==4 and all(.families[]; .rows==32 and (.stop|length)==1 and (.continue|length)==1))
' > intent-novelty.json
sha256sum verify-novel-intents.sh intent-novelty-planned.json intent-novelty.json > INTENT-NOVELTY.sha256

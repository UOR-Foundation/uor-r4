#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
base=/mnt/plexpool/uor-r4-corpus/runs
prior="$base/20261122-codex-home-handoff/capture"
immediate="$base/20261122-codex-pointer-role/capture"
cp "$prior/frozen-inputs.sha256" "$prior/reference-tool.sha256" .
sha256sum -c frozen-inputs.sha256 reference-tool.sha256 > frozen-inputs-check.txt
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
train=$(awk 'NR==4 {print $2}' frozen-inputs.sha256)
scan=$(awk 'NR==5 {print $2}' frozen-inputs.sha256)
reference=$(awk 'NR==1 {print $2}' reference-tool.sha256)
bins=owned-capture-target/release
"$reference" "$tokenizer" manifest.json > gold-base.json
jq -e --slurpfile manifest manifest.json '
  INDEX($manifest[0][]; .id) as $rows |
  map(. + ($rows[.id] | {ending,assignment,value_pair,matched_group,question})) |
  select(length==384 and all(.[]; (.gold|length)<=48 and .gold[-1]==1))
' gold-base.json > reference-final.json
sha256sum -c "$prior/checked-prior-manifests.sha256" > prior-manifests-check.txt
sha256sum -c immediate-predecessor.sha256 > immediate-predecessor-check.txt
jq --slurpfile immediate "$immediate/manifest.json" '. + $immediate[0]' "$immediate/prior-index.json" > prior-index.json
jq -e --slurpfile old prior-index.json '
  def overlap($new;$prior): [($new|unique)[] as $value | select($prior|index($value)) | $value];
  $old[0] as $old |
  {rows:length, prior_rows:($old|length), shared_ids:overlap(map(.id);$old|map(.id)),
   shared_values:overlap([.[]|.job_value,.home_value];[$old[]|.value,.job_value,.home_value]),
   shared_turns:overlap([.[]|.turns[]];[$old[]|.turns[]?])} |
   select(.shared_ids==[] and .shared_values==[] and .shared_turns==[])
' manifest.json > prior-overlap.json
jq 'map(.turns = [.job_value,.home_value])' manifest.json > train-value-input.json
"$scan" "$tokenizer" "$train" manifest.json > train-overlap.json
"$scan" "$tokenizer" "$train" train-value-input.json > train-value-overlap.json
jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' train-overlap.json train-value-overlap.json
"$bins/home-source-entry" "$tokenizer" "$PWD" planned > home-source-spans-planned.json
jq -e '
  group_by(.matched_group) |
  select(length == 64 and all(.[]; length==6 and
    (map([.ending,.intent])|unique|length)==6 and
    (map([.turns[0],.job_value,.home_value,.wording,.assignment])|unique|length)==1 and
    (group_by(.intent)|all(.[]; (map(. as $r | .turns[1]|rtrimstr($r.question))|unique|length)==1)))) |
  {matched_groups:length,attempted:(map(length)|add)}
' manifest.json > matched-check.json
find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > PRESEAL.sha256
sha256sum prepare-and-capture.sh manifest.json source-spans.json home-source-spans-planned.json   reference-cap-check.json frozen-inputs.sha256 reference-tool.sha256 frozen-inputs-check.txt   matched-check.json prior-overlap.json prior-manifests-check.txt train-overlap.json   train-value-overlap.json reference-final.json gold-base.json build.log   "$bins/third-period-ordinary-capture" "$bins/home-source-entry" >> PRESEAL.sha256
sha256sum -c PRESEAL.sha256 > preseal-check.txt
date -u +%FT%TZ > capture-start.utc
"$bins/third-period-ordinary-capture" "$PWD" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc

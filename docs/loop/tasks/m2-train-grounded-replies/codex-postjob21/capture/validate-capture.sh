#!/usr/bin/env bash
set -euo pipefail
cd "${1:?provide the Wick capture directory}"
root=$PWD
bins=owned-capture-target/release
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
check_source=$(awk 'NR == 6 {print $2}' frozen-inputs.sha256)

sha256sum -c PRESEAL.sha256 > preseal-check.txt
jq -r '.[] | "\(.id) exit status: 0"' manifest.json > expected-exits.txt
cmp expected-exits.txt exits.txt
jq -r '.[].id' manifest.json | while IFS= read -r id; do
  jq -cn --arg id "$id" --rawfile script "scripts/$id.json" \
    --rawfile transcript "transcripts/$id.json" --rawfile stderr "stderr/$id.txt" '$ARGS.named'
done > records.jsonl

jq -n --slurpfile manifest manifest.json --slurpfile spans source-spans.json \
  --slurpfile records records.jsonl -f tool/dispatch.jq > checked-dispatch.json
jq 'del(.reachability)' checked-dispatch.json > dispatch.json
jq '.reachability' checked-dispatch.json > reachability.json
jq '{job_form,home_form,rows:[.rows[]|{id,role,prompt,ordinary_reply,job_entry_start}]}' \
  dispatch.json > writer-input.json
"$check_source" --entry "$tokenizer" "$root" dispatch.json 128 > source-check.json
"$bins/home-source-entry" "$tokenizer" "$root" dispatch.json > home-source-spans.json
"$bins/user-intent-diff" "$tokenizer" "$root" captured > user-intent-diff.json

jq -e --slurpfile plan user-intent-diff-planned.json '
  map(del(.history_tokens,.stop.prompt_token_range,.continue.prompt_token_range)) == $plan[0]
' user-intent-diff.json > user-intent-diff-check.json
jq -e --slurpfile plan home-source-spans-planned.json --slurpfile diff user-intent-diff.json '
  INDEX($plan[0][]; .id) as $planned |
  INDEX(.[]; .id) as $actual |
  $diff[0] | length == 64 and all(.[]; . as $pair |
    ($pair.stop.id as $stop | $pair.continue.id as $continue |
      ($actual[$stop] | del(.id)) == ($actual[$continue] | del(.id))) and
    all([$pair.stop,$pair.continue][]; .id as $id |
      ($actual[$id] | .history_tokens as $n |
        .history_tokens = 0 |
        .home_entry_start -= $n | .home_value_start -= $n | .home_value_end -= $n
      ) == $planned[$id] and
      $actual[$id].history_tokens == $pair.history_tokens))
' home-source-spans.json > paired-source-address-check.json

jq -e --slurpfile spans home-source-spans.json '
  INDEX($spans[0][]; .id) as $by_id |
  if ($by_id|length) != (.rows|length) then error("home span coverage")
  else .rows |= map(.id as $id | ($by_id[$id].home_entry_start) as $entry |
    if ($entry|type) != "number" then error("missing home entry")
    else . + {home_entry_start:$entry} end)
  end
' writer-input.json > home-writer-input.json
jq -e --slurpfile prior writer-input.json '
  keys == ["home_form","job_form","rows"] and .home_form == 1553 and .job_form == 1223 and
  (.rows | length == 128 and all(.[]; .role == "job" and
    keys == ["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"])) and
  (.rows |= map(del(.home_entry_start))) == $prior[0]
' home-writer-input.json > home-writer-schema-check.json
jq '{current_user_spans_verified:length, standalone_separator_rows:
    ([.[] | select(.home_entry_start != .home_value_start)]|length)}' \
  home-source-spans.json > home-source-check.json

while IFS= read -r record; do
  id=$(jq -r '.id' <<< "$record")
  jq -rj '.script' <<< "$record" | cmp "scripts/$id.json"
  jq -rj '.transcript' <<< "$record" | cmp "transcripts/$id.json"
  jq -rj '.stderr' <<< "$record" | cmp "stderr/$id.txt"
done < records.jsonl
sha256sum records.jsonl > RECORDS.sha256
find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > CAPTURE.sha256
sha256sum PRESEAL.sha256 RECORDS.sha256 preseal-check.txt validate-capture.sh \
  capture-start.utc capture-end.utc capture.stdout expected-exits.txt exits.txt records.jsonl \
  checked-dispatch.json dispatch.json reachability.json writer-input.json home-writer-input.json \
  source-check.json home-source-spans.json home-source-check.json home-writer-schema-check.json \
  user-intent-diff.json user-intent-diff-check.json paired-source-address-check.json >> CAPTURE.sha256
sha256sum -c CAPTURE.sha256 > capture-check.txt

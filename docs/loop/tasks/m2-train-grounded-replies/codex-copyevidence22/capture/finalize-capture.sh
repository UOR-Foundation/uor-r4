#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
check_source=$(awk 'NR==6 {print $2}' frozen-inputs.sha256)
bins=owned-capture-target/release
test -s capture-end.utc
sha256sum -c PRESEAL.sha256 > preseal-check.txt
jq -r '.[] | "\(.id) exit status: 0"' manifest.json > expected-exits.txt
cmp expected-exits.txt exits.txt
jq -r '.[].id' manifest.json | while IFS= read -r id; do
  jq -cn --arg id "$id" --rawfile script "scripts/$id.json" \
    --rawfile transcript "transcripts/$id.json" --rawfile stderr "stderr/$id.txt" '$ARGS.named'
done > records.jsonl
jq -en --slurpfile manifest manifest.json --slurpfile spans source-spans.json \
  --slurpfile records records.jsonl -f tool/dispatch.jq > checked-dispatch.json
jq '{job_form,home_form,rows:[.rows[]|{id,role,prompt,ordinary_reply,job_entry_start}]}' checked-dispatch.json > writer-input.json
jq '.reachability' checked-dispatch.json > reachability.json
"$bins/home-source-entry" "$tokenizer" "$PWD" checked-dispatch.json > home-source-spans.json
jq -e --slurpfile home home-source-spans.json '
  INDEX($home[0][]; .id) as $home |
  if ($home|length) != (.rows|length) then error("home span coverage")
  else .rows |= map(. + {home_entry_start:$home[.id].home_entry_start}) end
' writer-input.json > home-writer-input.json
jq -e 'keys==["home_form","job_form","rows"] and (.rows|all(.[]; keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]))' home-writer-input.json > writer-schema.check
jq -es -f expected-openers.jq records.jsonl > expected-first-assistant-openers.json
jq -e --slurpfile manifest manifest.json --slurpfile job source-spans.json \
  --slurpfile home home-source-spans.json --slurpfile openers expected-first-assistant-openers.json \
  --slurpfile gold reference-final.json --slurpfile vocab "$tokenizer" \
  -f terminal-role-spans.jq home-writer-input.json > terminal-role-spans.json
"$check_source" --entry "$tokenizer" "$PWD" checked-dispatch.json "$(jq '.rows|length' checked-dispatch.json)" > source-check.json
jq '{rows:length,by_ending:(group_by(.ending)|map({ending:.[0].ending,terminal_ids:(map(.terminal_token)|unique),rows:length})),
  home_rivals:([.[]|select(.same_token_home_rivals|length>0)]|length),
  standalone_job_rows:([.[]|select(.job_start!=.job_value_start)]|length),
  standalone_home_rows:([.[]|select(.home_start!=.home_value_start)]|length),
  job_rivals:([.[]|select(.same_token_job_rivals|length>0)]|length),
  historical_job_rivals:([.[]|select(. as $r|.same_token_home_rivals|index($r.job_start))]|length)}' terminal-role-spans.json > terminal-source-summary.json
jq -e 'length == 384 and (map([.job_value,.home_value])|unique as $assignments|
  ($assignments|length)==16 and all($assignments[]; reverse as $swap | any($assignments[]; .==$swap)))' manifest.json > role-swap.check
test ! -s origin-main-novelty-hits.txt
"$bins/user-intent-diff" "$tokenizer" "$PWD" planned > user-intent-diff-planned.json
"$bins/user-intent-diff" "$tokenizer" "$PWD" captured > user-intent-diff.json
jq -e --slurpfile plan user-intent-diff-planned.json '
  length==192 and map(del(.history_tokens,.stop.prompt_token_range,.continue.prompt_token_range))==$plan[0]
' user-intent-diff.json > intent-diff.check
jq -e --slurpfile planned home-source-spans-planned.json '
  INDEX($planned[0][]; .id) as $by_id |
  all(.[]; . as $r | .history_tokens as $n |
    (.history_tokens=0 | .home_entry_start-=$n | .home_value_start-=$n | .home_value_end-=$n)==$by_id[$r.id])
' home-source-spans.json > planned-vs-captured-home.check
find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > CAPTURE.sha256
sha256sum PRESEAL.sha256 finalize-capture.sh expected-openers.jq terminal-role-spans.jq \
  capture-start.utc capture-end.utc capture.stdout exits.txt expected-exits.txt records.jsonl \
  checked-dispatch.json reachability.json writer-input.json home-writer-input.json writer-schema.check \
  home-source-spans.json expected-first-assistant-openers.json terminal-role-spans.json source-check.json \
  terminal-source-summary.json role-swap.check origin-main-novelty-hits.txt origin-main-novelty-revision.txt \
  user-intent-diff-planned.json user-intent-diff.json intent-diff.check planned-vs-captured-home.check \
  "$bins/user-intent-diff" >> CAPTURE.sha256
sha256sum -c CAPTURE.sha256 > capture-check.txt

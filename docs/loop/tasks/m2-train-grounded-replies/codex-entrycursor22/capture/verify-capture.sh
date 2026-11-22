#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
audit=$(realpath "${2:?Wick audit directory}")
packet="$PWD/home-writer-input.json"
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
sha256sum -c frozen-inputs.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION-TOOL.sha256 QUESTION.sha256 git-novelty.sha256 immediate-predecessor.sha256
test ! -s origin-main-novelty-hits.txt
jq -e '.rows==256 and .prior_rows==8096 and .shared_ids==[] and .shared_values==[] and .shared_turns==[]' prior-overlap.json
jq -e '.matched_groups==64 and .attempted==256' matched-check.json
jq -e 'keys==["home_form","job_form","rows"] and (.rows|length==256 and all(.[]; keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]))' "$packet"
jq -e 'length==256 and (group_by(.pair_id)|length==128) and
  (group_by(.value_pair)|length==8 and all(.[]; length==32)) and
  (group_by(.assignment)|length==2 and all(.[]; length==128)) and
  (group_by(.wording)|length==4 and all(.[]; length==64)) and
  (group_by(.ending)|map(.[0].ending)==["now","present"] and all(.[]; length==128)) and
  (group_by(.intent)|length==2 and all(.[]; length==128))' manifest.json
jq -e 'length==256 and all(.[]; .gold[-1]==1 and (.gold|length)<=48)' reference-final.json
jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' train-overlap.json train-value-overlap.json
jq -e '.==true' writer-schema.check role-swap.check intent-diff.check planned-vs-captured-home.check
jq -es --slurpfile packet "$packet" --slurpfile vocab "$tokenizer" --slurpfile source source-spans.json \
  --slurpfile span terminal-role-spans.json --slurpfile reference reference-final.json \
  -f review-physical-spans.jq records.jsonl > "$audit/physical-spans.json"
jq 'del(.records)' "$audit/physical-spans.json" > "$audit/physical-spans-summary.json"
jq 'map(.gold|length) | {min:min,max:max}' reference-final.json > "$audit/gold-cap-summary.json"

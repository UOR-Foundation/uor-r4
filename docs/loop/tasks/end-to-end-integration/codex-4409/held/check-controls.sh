#!/usr/bin/env bash
set -euo pipefail
# Finite captures from sealed truth, with no model execution.
[[ $# == 4 ]] || { echo 'usage: check-controls.sh 4408_SOURCE GRADER PACKET NEW_OUTPUT' >&2; exit 2; }
prior_source=$1
grader=$2
packet=$3
out=$4
umask 077
bash "$prior_source/check-grader.sh" "$grader" "$packet" "$out"
mkdir "$out/question_blind"
jq '{schema:"uor-r4.butterfly-v4-chat/1",dialogue_protocol:2,
    tokenizer_sha256,bos_id:0,eos_id:1,vocab_size:4096,checkpoint_sha256:"question_blind"}' \
    "$packet/projection.json" > "$out/question_blind/manifest.json"
jq -cn --slurpfile p "$packet/projection.json" --slurpfile t "$packet/truth.json" '
  ($t[0].rows|map(select(.cohort!="guard"))|group_by([.cohort,.passage,.family,.facts])
   | map(.[0] | {key:([.cohort,.passage,.family,.facts]|join("/")),value:.target})|from_entries) as $by_context
  | $t[0].rows[] | . as $row | ($p[0].rows[$row.id].prefix|length) as $n
  | ($by_context[[.cohort,.passage,.family,.facts]|join("/")] // .target)[:32] as $emitted
  | {id,prefix_u16le_sha256,emitted:$emitted,stop:(if $emitted[-1]==1 then "eos" else "cap" end),
     state_boundaries:[range(0; ($emitted|length)+(if $emitted[-1]==1 then 0 else 1 end))
                        | {tokens_seen:($n+.)}]}' > "$out/question_blind/capture.jsonl"
"$grader" "$packet" 32 "$out/frozen" "$out/question_blind" "$out/crossed" "$out/question-blind.json"
for label in grade invariance question-blind; do
  jq -f "$prior_source/summary.jq" "$out/$label.json" > "$out/$label.summary.json"
done
jq -ne --slurpfile g "$out/grade.summary.json" --slurpfile i "$out/invariance.summary.json" \
  --slurpfile q "$out/question-blind.summary.json" '
  def groups: [.arms[] | .both_requested_slots | [.train_wording,.held_known,.held_fresh]];
  def paired: [.arms[] | .paired | [.train_wording,.held_known,.held_fresh]];
  ($g[0]|groups) as $grades | ($i[0]|groups) as $invariance | ($q[0]|groups) as $question
  | ($q[0]|paired|.[1]|map(.exact_both)) as $question_pairs
  | if ($grades|map(map(.groups)))==[[6,4,4],[6,4,4],[6,4,4]]
       and ($grades|map(map(.four_exact)))==[[0,0,0],[0,0,0],[6,4,4]]
       and ($invariance[1]|map(.four_exact))==[0,0,0]
       and ($question[1]|map(.four_exact))==[0,0,0]
       and ($question[1]|map(.four_discriminating))==[0,0,0]
       and ($question_pairs|add)>0 then
      {cohort_order:["train_wording","held_known","held_fresh"],
       group_counts:($grades[2]|map(.groups)),
       exact_four_reply_groups:{perfect:($grades[2]|map(.four_exact)),
         immediate_eos:($grades[0]|map(.four_exact)),opposite_facts:($grades[1]|map(.four_exact)),
         fact_invariant:($invariance[1]|map(.four_exact)),question_blind:($question[1]|map(.four_exact))},
       question_blind_exact_pairs:$question_pairs}
    else error("failed planted four-reply controls") end' > "$out/receipt.json"

#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
out=$(realpath -m "${1:?new control output}")
mkdir "$out"
cd "$out"
jq -en --argjson test true --argjson reference '[]' --argjson raw '[]' --argjson codec '[]' \
    -f "$recipe/grade.jq" > unit-checks.json
jq -n '
  {role:"job",value:"test job",output_start:0,opener:[2997,1541,435],body:[91,92,16],
    source_start:3,source_period:5,decoy_offsets:[8],rival_offset:8,rival_next_id:73} as $job |
  {role:"home",value:"test home",output_start:6,opener:[617,2097,315],body:[91,73,16],
    source_start:8,source_period:10,decoy_offsets:[3],rival_offset:3,rival_next_id:92} as $home |
  {pair:"finite",cohort:"control",horizon:1,decision_offset:6,first_prompt:[0,98],
   second_suffix:[77,78,435,91,92,16,0,315,91,73,16]} as $common |
  [("stop","continue") as $completion |
    (if $completion=="stop" then [$job] else [$job,$home] end) as $units |
    $common + {id:$completion,completion:$completion,
       turns:["A",$completion],expected:([$units[]|.opener[],.body[]]+[1]),units:$units}]' > reference.json
jq -n '{model:{vocab:{"<eos>":1,"x":91,"y":92,"z":73}}}' > codec.json
for control in good early missing spurious decoy overwritten stale; do
    jq -c --arg x "$control" '
      def steps($ids; $decoy):
        [4294967295,4294967295,6,7,8,9,4294967295,4294967295,11,12,13,14,4294967295] as $read |
        [range(0; $ids|length) as $i | {words:([range(0;21)|0] +
          [(if $decoy and $i==9 then 7 else $read[$i] end),$ids[$i]])}];
      . as $refs |
      .[] as $r | $r.completion=="continue" as $go |
      (if $go and $x=="early" then $r.expected[:6]+[1]
       elif $go and $x=="missing" then $r.expected[:-1]
       elif $go and $x=="spurious" then $r.expected+[1]
       elif ($go|not) and $x=="overwritten" then $refs[1].expected
       else $r.expected end) as $ids |
      {id:$r.id,exit:0,record:{
       schema:"uor-r4.uor-chat-discrete-script/1",
       artifact_sha256:"2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
       tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
       question_reader_sha256:"9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
       protocol:"uor-r4.literal-role-dialogue/2",requested_turns:2,
       completed_turns:(if $ids[-1]==1 then 2 else 1 end),
       turns:[
        {user:$r.turns[0],prompt_ids:$r.first_prompt,
         reply_ids:(if $x=="stale" then [999,1] else [617,1] end),stop:"eos",
         question_reader_trace:{first:steps((if $x=="stale" then [999,1] else [617,1] end);false)}},
        {user:$r.turns[1],prompt_ids:($r.first_prompt+[617,1]+$r.second_suffix),
         reply_ids:$ids,stop:(if $ids[-1]==1 then "eos" else "reader_exhausted" end),
         question_reader_trace:{
          first:steps((if ($go|not) and $x=="overwritten" then $r.expected else $ids end);false),
          retry:(if ($go and $x=="decoy") or (($go|not) and $x=="overwritten")
             then steps($ids;($x=="decoy")) else null end)}}]}}' reference.json > "$control.jsonl"
done
grade() {
    jq -en --argjson test false --slurpfile reference reference.json --slurpfile raw "$1.jsonl" \
        --slurpfile codec codec.json -f "$recipe/grade.jq"
}
for control in good early missing decoy overwritten; do
    grade "$control" > "$control.grade.json"
    jq -ef "$recipe/summarize.jq" "$control.grade.json" > "$control.summary.json"
done
for invalid in spurious stale; do
    if grade "$invalid" > "$invalid.out" 2> "$invalid.err"; then
        echo "Expected invalid transcript to fail integrity validation: $invalid" >&2
        exit 1
    fi
    rg -q -F "invalid ordinary transcript:" "$invalid.err"
done
jq -en --slurpfile good good.summary.json --slurpfile early early.grade.json \
    --slurpfile missing missing.grade.json --slurpfile decoy decoy.grade.json \
    --slurpfile decoy_summary decoy.summary.json --slurpfile overwritten overwritten.summary.json '
 {opposite_exact_pair:($good[0].overall.returned|.exact_pairs_distinct==1
     and .opposite_decisions==1 and .exact_pairs_with_all_physical_reads==1),
  early_eos:($early[0][1].grade.returned.first_wrong|
     .offset==6 and .reason=="early_eos" and .actual_piece=="<eos>"),
  missing_eos:($missing[0][1].grade.returned.first_wrong|
     .offset==12 and .reason=="missing" and .expected_piece=="<eos>"),
  identical_id_rival:($decoy[0][1].grade|
    .first.units[1].physical_through_period and .returned.exact and
    (.returned.units[1]|.physical_equal_id_rival and (.physical_through_period|not))),
  exact_pair_without_exact_addresses:($decoy_summary[0].overall.returned|
    .exact_pairs_distinct==1 and .exact_pairs_with_all_physical_reads==0),
  legitimate_stop_overwritten:($overwritten[0].overall|
    .first.exact_pairs_distinct==1 and .returned.exact_pairs_distinct==0
    and .overwrote_exact_stop_on_retry==1),
  spurious_eos_rejected:true, stale_earlier_model_reply_rejected:true}
 | if all(.[];.) then . else error(tostring) end' > checks.json
jq -e --slurpfile baseline good.grade.json -f "$recipe/compare.jq" decoy.grade.json > compare-check.json
jq -e '.overall|.same_earlier_model_reply==2 and .same_tokens_returned==2' compare-check.json >/dev/null

jq -en --arg fixture reference -f "$recipe/home-action-fixtures.jq" > home-reference.json
for control in good early missing opposite wrong_opener overwritten; do
    jq -cn --arg fixture "$control" -f "$recipe/home-action-fixtures.jq" > "home-$control.jsonl"
    jq -en --argjson test false --slurpfile reference home-reference.json \
        --slurpfile raw "home-$control.jsonl" --slurpfile codec codec.json -f "$recipe/grade.jq" \
        > "home-$control.grade.json"
    jq -ef "$recipe/summarize.jq" "home-$control.grade.json" > "home-$control.summary.json"
done
jq -en --slurpfile good home-good.summary.json --slurpfile early home-early.grade.json \
    --slurpfile missing home-missing.grade.json --slurpfile opposite home-opposite.summary.json \
    --slurpfile opener home-wrong_opener.grade.json --slurpfile overwritten home-overwritten.summary.json '
 {exact_opposite_pair:($good[0].overall.returned|.exact_pairs_distinct==1
   and .exact_pairs_with_all_physical_reads==1 and .exact_home_stops==1
   and .repeat_opener_from_first_job==1),
  early_eos:($early[0][1].grade.returned|.first_wrong.offset==10 and .decision.early_eos
    and (.decision.exact_stop|not)),
  missing_eos:($missing[0][1].grade.returned.first_wrong|
    .offset==18 and .reason=="missing" and .expected==1),
  other_gold_with_eos:($opposite[0].overall.returned|
    .exact==0 and .opposite_action_with_eos==2 and .exact_pairs_distinct==0),
  equal_id_wrong_opener:($opener[0][1].grade.returned|
    .exact and .decision.equal_id_wrong_repeat_source and (.decision.emitted_repeat_from_first_job|not)),
  lost_exact_home_stop_on_real_retry:($overwritten[0].overall|
    .first.exact_home_stops==1 and .returned.exact_home_stops==0
    and .first_exact_stops_retried==1 and .overwrote_exact_stop_on_retry==1)}
 | if all(.[];.) then . else error(tostring) end' > home-checks.json

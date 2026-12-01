#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 1 ]] || { echo 'usage: strata-finite.sh FRESH_OUTPUT_DIR' >&2; exit 64; }
score_dir=$(cd "$(dirname "$0")" && pwd)
mkdir "$1"
cd "$1"
mkdir freeze grade
jq -nc '["a","b","c","d"] | to_entries[] | .key as $i | {
    case_id:.value, partition:"fit", prefix:[0,7,9,7,(34+$i),201],
    prefix_u16le_sha256:(.value*64), component:"c", passage_sha256:("f"*64),
    passage_bytes:{start:0,end:3},
    candidates:[range(1;5) as $at |
        {absolute:$at,id:([0,7,9,7,(34+$i)][$at]),role:"user",turn:0,
         original_bytes:{start:($at-1),end:$at}}]}' > freeze/fit-inputs.jsonl
jq -c '({"a":1,"b":3,"c":3,"d":2}[.case_id]) as $s |
    {case_id,prefix_u16le_sha256,
     source:{copy_tokens:{start:$s,end:($s+1)},first_id:.prefix[$s],response_ids:[.prefix[$s]]}}' \
    freeze/fit-inputs.jsonl > grade/questions.jsonl
jq -nc '[["a","b",true],["a","c",true],["a","d",false],["c","d",false]]
    | to_entries[] | .value as [$a,$b,$same] |
    {pair_id:("p"+(.key|tostring)),accepted:(.key<3),case_ids:[$a,$b],
     same_opening_id:$same,component:"c",passage_sha256:("f"*64)}' > grade/pairs.jsonl
jq -c 'select(.accepted)' grade/pairs.jsonl > grade/fit-rows.jsonl
jq -nc --slurpfile pairs grade/fit-rows.jsonl --slurpfile truth grade/questions.jsonl \
    --slurpfile inputs freeze/fit-inputs.jsonl -f "$score_dir/prepare-training.jq" > schedule.jsonl
for arm in frozen aligned exchanged; do
    jq -c --arg arm "$arm" \
        '({frozen:{a:1,b:1,c:1,d:1},aligned:{a:1,b:3,c:4,d:2},
           exchanged:{a:3,b:1,c:3,d:4}}[$arm][.case_id]) as $s |
         {case_id,arm:$arm,model_sha256:("0"*64),
          read_sha256:(({frozen:"1",aligned:"2",exchanged:"3"}[$arm])*64),
          prefix_u16le_sha256,query_prefix_index:5,candidate_count:4,pick:$s,
          selected:{kind:"source",prefix_index:$s,role:"user",token_id:.prefix[$s]}}' \
        freeze/fit-inputs.jsonl > "$arm.jsonl"
done
strata() {
    bash "$score_dir/strata.sh" "$1" freeze "$2" frozen.jsonl "$3" exchanged.jsonl
}
strata grade schedule.jsonl aligned.jsonl > strata.json
strata grade schedule.jsonl aligned.jsonl > strata-repeat.json
cmp strata.json strata-repeat.json
jq -e '.roster == {
          graded_train_pairs:4,accepted_train_pairs:3,accepted_unique_questions:4,
          matched_train_pairs:1,scheduled_questions:2,unscheduled_questions:2} and
    .aligned_strict_wins_over_both_controls.same_first_id_scheduled_matching == 1 and
    (.arms | INDEX(.arm) |
        .aligned.cases.scheduled.correct_original_start == 2 and
        .aligned.cases.unscheduled.correct_original_start == 1 and
        .aligned.cases.unscheduled.selected_role_and_range ==
          [{value:{role:"user",region:"outside_passage"},count:1},
           {value:{role:"user",region:"passage"},count:1}] and
        .aligned.pairs.one_question_scheduled.pairs == 2 and
        .aligned.pairs.all.both_picks_inside_passage == 2 and
        .frozen.pairs.all.fixed_original_occurrence == 3 and
        .frozen.pairs.all.fixed_passage_occurrence == 3 and
        .frozen.cases.all.most_selected_ordinal == {value:1,count:4} and
        .exchanged.pairs.same_first_id.both_partner == 1 and
        .exchanged.pairs.all.changed_original_occurrence == 2)' strata.json >/dev/null
reject() {
    local name=$1 expected=$2
    shift 2
    if strata "$@" > "$name.out" 2> "$name.err"; then
        echo "unexpected $name acceptance" >&2
        exit 1
    fi
    grep -Fq "$expected" "$name.err"
}
jq -c '.a.source.prefix_index=3' schedule.jsonl > wrong-schedule.jsonl
reject wrong_schedule 'schedule differs' grade wrong-schedule.jsonl aligned.jsonl
jq -c 'if .case_id=="c" then .pick=3 else . end' aligned.jsonl > wrong-pick.jsonl
reject wrong_pick 'source identity or original role/range differs' grade schedule.jsonl wrong-pick.jsonl
mkdir wrong-grade
cp grade/{questions,fit-rows}.jsonl wrong-grade/
jq -c 'if .pair_id=="p2" then .accepted=false else . end' grade/pairs.jsonl > wrong-grade/pairs.jsonl
reject wrong_census 'accepted TRAIN pair census differs' wrong-grade schedule.jsonl aligned.jsonl
echo 'finite schedule, pair and occurrence strata reproduced exactly; three integrity faults refused'

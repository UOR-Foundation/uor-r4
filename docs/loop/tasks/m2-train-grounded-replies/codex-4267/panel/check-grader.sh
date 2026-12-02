#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?prepared panel}")
out=$(realpath -m "${2:?new grader controls directory}")
mkdir "$out"
cd "$out"
jq -ec 'map(select(.admission=="take"))[0:2] | select(length==2 and .[0].pair==.[1].pair and
    map(.completion)==["stop","home"])' "$panel/train-v1/train/reference.json" > reference.json
jq -ec --slurpfile selected reference.json '
  [$selected[0][].role_pair] as $pairs |
  map(select(.first=="home" and (.role_pair as $p | $pairs | index($p)!=null))) |
  select(length==2)' "$panel/train-v1/train/reference.json" > opposite.json
anchor="$panel/train-v1/provenance/greeting.trace.json"
artifact=$(jq -er '.artifact_sha256' "$anchor")
codec=$(jq -er '.tokenizer_sha256' "$anchor")

for fixture in good no_source rival early_eos lost_stop bogus_eos extra_eos false_claim stale_history \
    forged_previous routed early_switch missing_first_copy wrong_role policy_defer policy_no_match unreached; do
    jq -cn -L "$recipe" --arg fixture "$fixture" --slurpfile reference reference.json \
        --slurpfile greeting "$anchor" --slurpfile opposite opposite.json \
        -f "$recipe/fixtures.jq" > "$fixture.jsonl"
    code=0
    jq -en -L "$recipe" --arg group fixture --arg artifact "$artifact" --arg codec "$codec" \
        --slurpfile reference reference.json --slurpfile raw "$fixture.jsonl" \
        -f "$recipe/grade.jq" > "$fixture.grade.json" 2> "$fixture.stderr" || code=$?
    case "$fixture" in
        bogus_eos) test "$code" -ne 0 && rg -q 'claimed reply IDs or EOS' "$fixture.stderr" ;;
        extra_eos) test "$code" -ne 0 && rg -q 'EOS is followed by another' "$fixture.stderr" ;;
        false_claim) test "$code" -ne 0 && rg -q 'structured learned read disagrees' "$fixture.stderr" ;;
        stale_history) test "$code" -ne 0 && rg -q 'generated assistant history' "$fixture.stderr" ;;
        forged_previous|early_switch) test "$code" -ne 0 && rg -q 'contradicts the raw cursor transition' "$fixture.stderr" ;;
        missing_first_copy) test "$code" -ne 0 && rg -q 'routing claim disagrees' "$fixture.stderr" ;;
        *) test "$code" -eq 0 ;;
    esac
done
jq -en --slurpfile good good.grade.json --slurpfile no_source no_source.grade.json \
    --slurpfile rival rival.grade.json --slurpfile early early_eos.grade.json \
    --slurpfile retry lost_stop.grade.json '
  {full_physical_trajectory:all($good[0][];.returned.exact and .visible_exact and
       .returned.all_sourced and .returned.all_cursors and .returned.final_read.kind==3),
   visible_without_source:all($no_source[0][]; .returned.exact and .visible_exact and
       (.returned.all_sourced|not) and (.returned.all_cursors|not)),
   same_id_rival:($rival[0][1] | .returned.exact and .returned.units[2].same_id_rival and
       (.returned.units[2].sourced_through_period|not)),
   early_eos:($early[0][1].returned | (.exact|not) and .first_error.reason=="early_eos" and
       .first_error.offset==.decision.at),
   actual_retry_loses_stop:($retry[0][0] | .retry and .first.exact and (.returned.exact|not)),
   bogus_eos_rejected:true, extra_eos_rejected:true, false_claim_rejected:true, stale_history_rejected:true}
  | if all(.[];.) then . else error(tostring) end' > checks.json
date -u +%FT%T.%NZ > checked.utc
jq -e -f "$recipe/summary.jq" good.grade.json > good.summary.json
jq -e '.overall.returned | .issued==2 and .reached==2 and .exact==2 and
  .exact_with_cursors==2 and .fourth_sourced_through_period==1 and
  .action_pairs=={issued:1,passed:1} and .action_pairs_auth=={issued:1,passed:1}' \
  good.summary.json > summary.check

jq -en --slurpfile routed routed.grade.json --slurpfile wrong wrong_role.grade.json \
    --slurpfile defer policy_defer.grade.json --slurpfile tie policy_no_match.grade.json \
    --slurpfile missing unreached.grade.json --slurpfile rival rival.grade.json '
  {routed_switch:all($routed[0][];.returned.exact_authenticated and
    .returned.decision.verified_period and .routing.release_reached and
    .routing.opening.target==0 and .routing.released.target==1),
   physically_authentic_wrong_opening:all($wrong[0][];.returned.actual_first_role=="home" and
    (.returned.first_role_correct|not) and .returned.first_error.offset==0 and
    (.returned.decision.verified_period|not)),
   explicit_pre_output_deferral:all($defer[0][];.admission.event=="policy_defer" and
    .admission.pre_output_deferral and .admission.explicit_zero_token_defer and
    .admission.grounded_tokens==0 and .returned.stop=="eos"),
   no_match_pre_output_deferral:all($tie[0][];.admission.event=="policy_no_match" and
    .admission.pre_output_deferral and (.admission.explicit_zero_token_defer|not) and
    .admission.grounded_tokens==0 and .returned.stop=="eos"),
   unreached_counts:all($missing[0][];(.reached|not) and .unreached_error.reason=="unreached" and
     .unreached_error.offset==0 and .unreached_error.actual==null),
   same_id_rival_blocks_authenticated_release:($rival[0][1].returned.decision.verified_period|not),
   forged_cursor_previous_rejected:true, phase_switch_before_release_rejected:true,
   route_without_authentic_first_copy_rejected:true}
  | if all(.[];.) then . else error(tostring) end' > routing-checks.json
jq -en --slurpfile before no_source.grade.json --slurpfile after policy_defer.grade.json \
  -f "$recipe/compare.jq" > compare.fixture.json
jq -e '.summary.same_genuine_history==2 and .summary.same_returned==2 and
  .summary.exact_horizon_pairs=={issued:1,before:1,after:1,both:1,gained:0,lost:0}' \
  compare.fixture.json > compare.check

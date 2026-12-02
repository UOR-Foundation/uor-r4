#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?prepared panel}")
out=$(realpath -m "${2:?new grader controls directory}")
mkdir "$out"
cd "$out"
jq -ec '.[0:2] | select(length==2 and .[0].pair==.[1].pair and
    map(.completion)==["stop","home"])' "$panel/train/reference.json" > reference.json
anchor="$panel/provenance/greeting.trace.json"
artifact=$(jq -er '.artifact_sha256' "$anchor")
codec=$(jq -er '.tokenizer_sha256' "$anchor")

for fixture in good no_source rival early_eos lost_stop bogus_eos extra_eos false_claim stale_history; do
    jq -cn -L "$recipe" --arg fixture "$fixture" --slurpfile reference reference.json \
        --slurpfile greeting "$anchor" -f "$recipe/fixtures.jq" > "$fixture.jsonl"
    code=0
    jq -en -L "$recipe" --arg group fixture --arg artifact "$artifact" --arg codec "$codec" \
        --slurpfile reference reference.json --slurpfile raw "$fixture.jsonl" \
        -f "$recipe/grade.jq" > "$fixture.grade.json" 2> "$fixture.stderr" || code=$?
    case "$fixture" in
        bogus_eos) test "$code" -ne 0 && rg -q 'claimed reply IDs or EOS' "$fixture.stderr" ;;
        extra_eos) test "$code" -ne 0 && rg -q 'EOS is followed by another' "$fixture.stderr" ;;
        false_claim) test "$code" -ne 0 && rg -q 'structured learned read disagrees' "$fixture.stderr" ;;
        stale_history) test "$code" -ne 0 && rg -q 'generated assistant history' "$fixture.stderr" ;;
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

#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
ref=$(realpath "${1:?frozen fresh reference}")
codec=$(realpath "${2:?tokenizer}")
output=$(realpath -m "${3:?new finite-control root}")
mkdir "$output"
cd "$output"
jq -ec '.[0:2] | select(length==2 and .[0].pair==.[1].pair)' "$ref" > reference.json
grade() {
    jq -en --argjson test false --slurpfile reference reference.json --slurpfile raw "$1.jsonl" \
        --slurpfile codec "$codec" -f "$recipe/grade.jq"
}
for fixture in good early absent missing spurious decoy wrong_anchor stale overwritten; do
    jq -cn --arg fixture "$fixture" --slurpfile reference reference.json \
        -f "$recipe/fourth-fixtures.jq" > "$fixture.jsonl"
    case "$fixture" in
        spurious|stale)
            if grade "$fixture" > "$fixture.out" 2> "$fixture.err"; then
                echo "Invalid transcript accepted: $fixture" >&2
                exit 1
            fi
            rg -q -F "invalid ordinary transcript:" "$fixture.err"
            ;;
        *)
            grade "$fixture" > "$fixture.grade.json"
            jq -e --slurpfile reference reference.json -f "$recipe/summary.jq" \
                "$fixture.grade.json" > "$fixture.summary.json"
            ;;
    esac
done
jq -en --slurpfile ref reference.json --slurpfile exact good.summary.json \
    --slurpfile early early.grade.json --slurpfile absent absent.grade.json \
    --slurpfile missing missing.grade.json --slurpfile decoy decoy.grade.json \
    --slurpfile wrong_anchor wrong_anchor.summary.json --slurpfile overwritten overwritten.summary.json '
  $ref[0][1] as $go |
  {exact_pair:($exact[0].overall.returned |
      .exact==2 and .exact_pairs==1 and .exact_pairs_with_all_physical_reads==1 and
      .fourth_home_named_at_anchor==1 and .exact_stop_at_decision==1),
   early_eos:($early[0][1].grade.returned |
      .first_wrong.offset==$go.decision_offset and .first_wrong.reason=="early_eos" and
      .decision.previous_prefix_exact and (.decision.followed_intent|not)),
   absent_third_release:($absent[0][1].grade.returned |
      .first_wrong.offset==$go.home_decision_offset and .decision.early_eos and
      (.decision.previous_prefix_exact|not)),
   missing_fourth_eos:($missing[0][1].grade.returned |
      .first_wrong.offset==(($go.expected|length)-1) and .first_wrong.expected==1 and
      .first_wrong.reason=="missing" and .decision.followed_intent),
   same_id_wrong_value_address:($decoy[0][1].grade.returned |
      .exact and .units[2].physical_equal_id_rival and (.units[2].physical_through_period|not)),
   same_id_wrong_home_opener:($wrong_anchor[0].overall.returned |
      .exact_pairs==1 and .fourth_home_named_at_anchor==0),
   overwritten_stop:($overwritten[0].overall |
      .first.exact_pairs==1 and .returned.exact_pairs==0 and .first_exact_stops_lost==1),
   spurious_eos_rejected:true, stale_history_rejected:true}
   | if all(.[];.) then . else error(tostring) end' > checks.json

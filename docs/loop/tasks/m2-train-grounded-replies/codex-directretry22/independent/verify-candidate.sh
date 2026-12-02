#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?direct retry run directory}")
prior=$(realpath "${2:?frozen #4167 predecessor directory}")
candidate=$(realpath "${3:?candidate writer directory}")
audit=$(realpath "${4:?independent audit directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$candidate/calibration"
sha256sum -c inputs.sha256 calibration.sha256
grep -E '^test result: ok\. 91 passed; 0 failed; 0 ignored; 0 measured;' ../final-runtime-tests.log
for test_name in literal_remains_sourceless_and_only_original_job_role_can_supply_alternative \
  direct_successors_require_contiguous_address_and_genuine_release direct_cohorts_bind_distinct_misses_and_native_winners; do
  grep -E "^test .*::${test_name} \.\.\. ok$" ../final-runtime-tests.log
done

sealed_input=$(sed -n '5s/^[^ ]*  //p' inputs.sha256)
sealed_capture=$(dirname "$sealed_input")
for state in nothing home; do
  raw="prior-calibration-$state-baseline.json"
  rolling_id=$(jq -er '[.[] | select(any(.baseline.passes[0].miss_events[];
      .decision.action == "job_value_copy" and .dependency.floor > 0)) | .id] |
    if length == 1 then .[0] else error("expected one historical rolling-floor row") end' "$raw")
  sub="$audit/rolling-$state"
  mkdir "$sub"
  jq -e --arg id "$rolling_id" '.rows|=map(select(.id==$id))' "$sealed_input" > "$sub/input.json"
  for spec in reference-final terminal-role-spans; do
    jq -e --arg id "$rolling_id" 'map(select(.id==$id))' "$sealed_capture/$spec.json" > "$sub/$spec.json"
  done
  jq -e --arg id "$rolling_id" 'map(select(.id==$id))' "$raw" > "$sub/baseline.json"
  jq -e --arg id "$rolling_id" 'map(select(.id==$id))' "prior-calibration-$state-both.json" > "$sub/both.json"
  jq -e '.[] | .baseline.passes[0] |
    [.miss_events[] | select(.decision.action == "job_value_copy" and .dependency.floor > 0) |
      {index, floor:.dependency.floor, resolution}] |
    if map(.floor) == [1,2,3] then . else error("expected three rolling-floor successors") end' \
    "$sub/both.json" > "$sub/receipts.json"
  jq -ce --arg arm both --arg state "$state" --slurpfile packet "$sub/input.json" \
    --slurpfile gold "$sub/reference-final.json" --slurpfile spans "$sub/terminal-role-spans.json" \
    --slurpfile prior "$sub/baseline.json" -f "$recipes/readback.jq" "$sub/both.json" > "$sub/score.jsonl"
  jq -e 'all(.[]; .resolution == "direct_advance_alternative")' "$sub/receipts.json" >/dev/null
  jq -e '.retried|not' "$sub/score.jsonl" >/dev/null
  jq -c --arg state "$state" '{state:$state,rolling_successors:.}' "$sub/receipts.json"
done

for state in nothing home; do
  cmp "prior-fresh-$state-baseline.json" "$prior/results/direct-$state.json"
  cmp "prior-calibration-$state-baseline.json" "$prior/writer/calibration/direct-$state.json"
  cmp "off-role-$state-baseline.json" "$prior/writer/calibration/off-direct-$state.json"
  printf '%s baseline byte-for-byte with frozen predecessor on all three cohorts\n' "$state"
  for arm in form advance both; do
    test ! -s "off-role-$state-$arm.stderr"
    jq -e --arg policy "$arm" --slurpfile frozen "off-role-$state-baseline.json" '
      length > 0 and all(.[] | .baseline.passes[]; .direct_retry_evidence as $e |
      $e.policy == $policy and $e.form == null and $e.advance == [] and
      $e.retry_event_ordinals == .copy_evidence.retry_event_ordinals) and
      (map(del(.baseline.passes[].direct_retry_evidence)) == $frozen[0])
    ' "off-role-$state-$arm.json" >/dev/null
    printf '%s %s off-role trace matches the frozen baseline\n' "$state" "$arm"
    jq -ce --arg arm "$arm" --arg state "$state" \
      --slurpfile packet "$prior/capture/home-writer-input.json" \
      --slurpfile gold "$prior/capture/reference-final.json" \
      --slurpfile spans "$prior/capture/terminal-role-spans.json" \
      --slurpfile prior "$prior/results/direct-$state.json" \
      -f "$recipes/readback.jq" "prior-fresh-$state-$arm.json" |
      jq -s --arg arm "$arm" --arg state "$state" '
        if length == 256 then {arm:$arm,state:$state,rows:length,retries:map(select(.retried))|length}
        else error("historical calibration census") end
      '
  done
done

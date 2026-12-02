#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
traces=$(realpath "${2:?preheld candidate calibration root required}")
old="$(dirname "$run")/20261122-codex-job-relation"
historical="$(dirname "$run")/20261122-codex-role-handoff"
audit="$run/audit"
pieces=$(sed -n '1s/^.*  //p' "$audit/token-pieces.sha256")
strict="$historical/capture/home-writer-input.json"
prior_ref="$historical/capture/reference-final.json"
prior_manifest="$historical/capture/manifest.json"

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
(cd "$traces" && sha256sum --strict -c calibration.sha256 inputs.sha256) > calibration-origin.check
test "$(sed -n '4s/^.*  //p' "$traces/inputs.sha256")" = "$strict"
cmp "$old/writer/calibration/relation-veto.json" "$traces/relation-veto.json"
jq -cn --slurpfile refs "$prior_ref" --slurpfile design "$prior_manifest" --slurpfile strict "$strict" '
  ($refs[0]|INDEX(.id)) as $ref | ($design[0]|INDEX(.id)) as $m |
  {cases:[$strict[0].rows[] | . as $i | $ref[.id] as $g |
    ($i.prompt|length)-6 as $fence |
    ($i.prompt|
      [range(0;length-3) as $at | select(.[$at:$at+4]==[201,55,2728,28])|$at+4]|last) as $current |
    (first(range($i.job_entry_start;$current)|select($i.prompt[.]==16))) as $jp |
    (first(range($i.home_entry_start;$fence)|select($i.prompt[.]==16))) as $hp |
    ($g + {owed:true,terminal_action:($g.fourth_role//"stop"),
      current_user:[$current,$fence],repeat_clause:$m[.id].third,prompt:$i.prompt,
      bounds:{job:[$i.job_entry_start,$jp],home:[$i.home_entry_start,$hp]}})]}
' > historical-packet.json
for arm in relation-veto pending-none pending-job pending-inferred; do
  test ! -s "$traces/$arm.stderr"
  jq -ecf score.jq --arg mode "$arm" --slurpfile strict "$strict" \
    --slurpfile packet historical-packet.json --slurpfile pieces "$pieces" \
    "$traces/$arm.json" > "calibration-$arm.json"
done
jq -es '
  def returned: map(.phases[-1]);
  (.[0]|returned) as $none | (.[1]|returned) as $job | (.[2]|returned) as $inferred |
  if (all([$none,$job,$inferred][]; length==320) and
    all($none[]; .pending.bit==false and .pending.opportunity!=null and
      .pending.terminal.index==.periods[1]+1) and
    all($job[]; .third_job.physical and .pending.bit and
      .pending.repeated_period.index==.periods[2] and .pending.terminal.index==.periods[2]+1) and
    all($inferred[]; .pending.inference.bit and .pending.inference.status=="job_action_bound") and
    ($none|map(.reply))!=($job|map(.reply)) and ($job|map(.reply))==($inferred|map(.reply)))
  then {cases:($job|length),early_terminal:($none|length),authenticated_repeat:($job|length),
    late_terminal:($job|length),positive_inferred:($inferred|length),
    branch_order:($job|group_by(.pending.opportunity.order)|map({order:.[0].pending.opportunity.order,rows:length}))}
  else error("historical calibration requires both constant branches and later terminal, with actual distinct output") end
' calibration-{pending-none,pending-job,pending-inferred}.json > calibration.json
sha256sum "$traces"/{relation-veto,pending-none,pending-job,pending-inferred}.json historical-packet.json \
  calibration-{relation-veto,pending-none,pending-job,pending-inferred}.json calibration.json > calibration.sha256
sha256sum --strict -c calibration.sha256 > calibration.check

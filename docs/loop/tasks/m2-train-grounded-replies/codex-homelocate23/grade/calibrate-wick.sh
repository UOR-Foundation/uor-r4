#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run root}")
stage=$(realpath "${2:?empty preflight stage}")
previous="$(dirname "$root")/20261123-codex-homevalue"
cd "$root/grade"
(
  cd "$previous/grade"
  sha256sum --strict --quiet -c FIT.sha256
  cd "$previous/results"
  sha256sum --strict --quiet -c raw.sha256
)
jq -ec '
  def pick(find): first(.[]|select(find)|.id);
  [pick(.terminal=="stop" and .rows.auth[-1].physical_exact),
   pick(.terminal=="home" and .rows.auth[-1].event.status=="native_ready" and .rows.auth[-1].physical_exact),
   pick(.terminal=="home" and .rows.auth[-1].event.applied and .rows.wrong[-1].literal_first_wrong!=null),
   pick((.rows.auth|length)==2 and .rows.auth[-1].event.applied)] |
  select(length==4 and (unique|length)==4)
' "$previous/grade/results/joined.json" > "$stage/calibration-ids.json"
jq -ec --slurpfile ids "$stage/calibration-ids.json" 'map(select(.id as $id|$ids[0]|index($id)) |
  .home_declaration={marker_start:(.current_user[0]+(first(.prompt[.current_user[0]:.sources.home[0]] |
    to_entries[] | select(.value==16)|.key))+1)})' "$previous/grade/packet.json" > "$stage/calibration-packet.json"
for arm in auth wrong; do
  jq -ec --slurpfile ids "$stage/calibration-ids.json" 'map(select(.id as $id|$ids[0]|index($id)))' \
      "$previous/results/$arm.json" > "$stage/calibration-$arm.json"
done
jq -ec --slurpfile packet "$stage/calibration-packet.json" '
  ($packet[0]|INDEX(.id)) as $w | map(. as $row|$w[.id] as $ref |
    $ref.sources.home[0] as $home | $ref.sources.job[0] as $job |
    .home_locator={status:"accepted",current_user:$ref.current_user,candidate_count:1,
      candidate:{declaration_start:$ref.home_declaration.marker_start,value_start:$home,value_end:$ref.sources.home[1]},
      candidate_token:.prompt[$home],proposed_start:$home,proposed_token:.prompt[$home],
      same_token:(.prompt[$home]==.prompt[$job]),source_verified:true,admitted_start:$home})
' "$stage/calibration-auth.json" > "$stage/calibration-discovered.json"
jq -ec --slurpfile packet "$stage/calibration-packet.json" '
  ($packet[0]|INDEX(.id)) as $w | map($w[.id].sources.job[0] as $job |
    .home_locator |= (.status="wrong_address" | .source_verified=false | .proposed_start=$job |
                     .proposed_token=.candidate_token | .admitted_start=null) |
    .baseline={reply:[],steps:[],passes:[],empty_read_retry:null})
' "$stage/calibration-discovered.json" > "$stage/calibration-job.json"
score() {
  jq -ec --slurpfile prior "$stage/calibration-auth.json" --slurpfile supplied "$stage/calibration-auth.json" \
    --slurpfile discovered "$1" --slurpfile job "$2" --slurpfile late "$stage/calibration-wrong.json" \
    -f score.jq "$stage/calibration-packet.json"
}
score "$stage/calibration-discovered.json" "$stage/calibration-job.json" > "$stage/calibration-joined.json"
jq -e '
  length==4 and all(.[]; .same_trace and .locator.discovered.original_exact and .locator.job.original_exact and
    .locator.job.status=="wrong_address" and .rows.job==[]) and
  any(.[];.terminal=="stop" and .rows.discovered[-1].physical_exact) and
  any(.[];.rows.discovered[-1].event.status=="native_ready") and
  any(.[];(.rows.discovered|length)==2 and .rows.discovered[0].literal_first_wrong!=null and
    .rows.discovered[-1].physical_exact and .rows.late[-1].physical_first_wrong!=null) and
  any(.[];.rows.discovered[-1].event.applied and .rows.discovered[-1].event_copy.cursor_through_period and
    .rows.discovered[-1].event_copy.existing_release_observed and .rows.discovered[-1].event_copy.eos_after_physical_period)
' "$stage/calibration-joined.json" >/dev/null
printf '%s\n' 'Four sealed #4205 traces validated physically through prior supplied and late modes with synthetic admission wrappers.' > "$stage/calibration.check"

jq -c '.[0].baseline.reply=[1]' "$stage/calibration-job.json" > "$stage/mutated-rejection.json"
if score "$stage/calibration-discovered.json" "$stage/mutated-rejection.json" \
    > "$stage/mutated-rejection.out" 2> "$stage/mutated-rejection.stderr"; then
  echo 'An admission refusal with a forged EOS passed' >&2
  exit 1
fi
grep -F 'rejected locator emitted or invoked generation or retry' "$stage/mutated-rejection.stderr" >> "$stage/calibration.check"

jq -c '.[0].home_locator |= (.proposed_start=.candidate.value_start)' "$stage/calibration-job.json" \
  > "$stage/mutated-foil-address.json"
if score "$stage/calibration-discovered.json" "$stage/mutated-foil-address.json" \
    > "$stage/mutated-foil-address.out" 2> "$stage/mutated-foil-address.stderr"; then
  echo 'A job foil with a home proposal passed' >&2
  exit 1
fi
grep -F 'inconsistent locator receipt or equal-token job control' "$stage/mutated-foil-address.stderr" >> "$stage/calibration.check"

jq -c '
  (first(to_entries[] as $row | $row.value.baseline.passes|to_entries[] |
    .value.role_handoff.pending_action.home_value as $e |
    select($e.applied and .value.steps[$e.index+2]!=null) |
    [$row.key,.key,$e.index+2])) as [$r,$p,$i] |
  .[$r].baseline.passes[$p].steps[$i].incoming_cursor += 1 |
  if $p==((.[$r].baseline.passes|length)-1) then
    .[$r].baseline.steps[$i].incoming_cursor += 1
  else . end
' "$stage/calibration-discovered.json" > "$stage/mutated-cursor.json"
if score "$stage/mutated-cursor.json" "$stage/calibration-job.json" \
    > "$stage/mutated-cursor.out" 2> "$stage/mutated-cursor.stderr"; then
  echo 'An authenticated entry with a forged following cursor passed' >&2
  exit 1
fi
grep -F 'raw cursor or persisted cursor disagrees' "$stage/mutated-cursor.stderr" >> "$stage/calibration.check"

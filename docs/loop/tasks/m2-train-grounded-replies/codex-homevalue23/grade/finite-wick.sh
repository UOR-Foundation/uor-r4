#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?run root}")
stage=$(realpath "${2:?new finite check directory}")
fixture="$root/writer/finite"
cd "$root/grade"
cmp "$fixture/predecessor.json" "$fixture/baseline.json"
jq -ec --slurpfile input "$fixture/input.json" '
  def need($condition;$message): if $condition then . else error($message) end;
  ($input[0].rows|INDEX(.id)) as $strict |
  [.[]|. as $row|.prompt as $p|
    (first(range(4;($p|length)-6)|select($p[.:.+6]==[201,35,560,652,714,28])))+6 as $a |
    (first(range($a;($p|length))|select($p[.]==1))) as $b |
    ($b+5) as $lo | (($p|length)-6) as $hi |
    $strict[.id] as $s |
    $s.job_entry_start as $job |
    $s.home_entry_start as $home |
    (first(range($home;$hi)|select($p[.]==16))) as $hp |
    (first(range($job;$a)|select($p[.]==16))) as $jp |
    (first(range($a;$b-2)|select($p[.:.+3]==[617,2097,315])))+1 as $live |
    need($s.prompt==$p and $home>=$lo and $home<$hp and $job>4 and $job<$jp and
         $p[$home-2:$home]==[2097,315] and $p[$job-2:$job]==[1541,435] and
         (($hp-$home)!=($jp-$job) or any(range(0;$hp-$home); $p[$home+.]!=$p[$job+.])) and
         $p[$b+1:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28];
         "finite input lacks original declarations or role fences for "+.id) |
    {id,prompt,assistant:[$a,$b],current_user:[$lo,$hi],
     sources:{home:[$home,$hp],job:[$job,$jp]}, terminal:"home",
     gold:.baseline.reply,copy_sources:[],home_offset:null,
     auth_address:$live,rival_addresses:[range($lo;$hi)|select($p[.]==2097)]}]
' "$fixture/baseline.json" > "$stage/finite-packet.json"

args=(--slurpfile prior "$fixture/predecessor.json" --slurpfile baseline "$fixture/baseline.json")
jq -ec "${args[@]}" --slurpfile auth "$fixture/auth.json" --slurpfile wrong "$fixture/wrong.json"   -f score.jq "$stage/finite-packet.json" > "$stage/finite-joined.json"
jq -ec '
  [.[]|.rows.auth[]|select(.event.applied)] as $accepted |
  [.[]|.rows.wrong[]|select(.event.status=="wrong_address")] as $refused |
  {rows:length,accepted:($accepted|length),refused:($refused|length),
   accepted_cursor_through_period:([$accepted[]|select(.event_copy.cursor_through_period)]|length),
   accepted_existing_release:([$accepted[]|select(.event_copy.existing_release_observed)]|length),
   next_after_accepted_period:([$accepted[].event_copy|select(.physical_period) | .after_period |
    {state,token:.step.emitted,action:.step.action}]|group_by(.)|map({next:.[0],attempts:length})),
   preserved_native_value:([.[]|.rows.auth[]|select(.event.status=="native_ready")]|length),
   preserved_native_eos:([.[]|.rows.auth[]|select(.event.status=="native_eos")]|length)} |
  select(.rows>0 and .accepted>0 and .accepted<=.refused and
    .accepted_cursor_through_period>0 and .accepted_existing_release>0 and .preserved_native_value>0)
' "$stage/finite-joined.json" > "$stage/finite-provenance.json"

jq -c '
  (first(to_entries[] | . as $row | .value.baseline.passes|to_entries[] |
    select(.value.role_handoff.pending_action.home_value.status=="wrong_address") | [$row.key,.key])) as [$r,$p] |
  .[$r].baseline.passes[$p].role_handoff.pending_action.home_value.proposed_source=
    .[$r].baseline.passes[$p].role_handoff.pending_action.home_value.expected_source
' "$fixture/wrong.json" > "$stage/mutated-foil.json"
if jq -ec "${args[@]}" --slurpfile auth "$fixture/auth.json" --slurpfile wrong "$stage/mutated-foil.json"     -f score.jq "$stage/finite-packet.json" > "$stage/mutated-foil.out" 2> "$stage/mutated-foil.stderr"; then
  echo 'Independent grader accepted an equal-token foil with the wrong physical proposal' >&2
  exit 1
fi
grep -F 'original home, original-job equal-token foil or entry authentication disagrees'     "$stage/mutated-foil.stderr" > "$stage/finite-corruption.check"

jq -c '
  (first(to_entries[] as $row | $row.value.baseline.passes|to_entries[] |
    .value.role_handoff.pending_action.home_value as $e |
    select($e.applied and .value.steps[$e.index+2]!=null) |
    [$row.key,.key,$e.index+2])) as [$r,$p,$i] |
  .[$r].baseline.passes[$p].steps[$i].incoming_cursor += 1 |
  if $p==((.[$r].baseline.passes|length)-1) then
    .[$r].baseline.steps[$i].incoming_cursor += 1
  else . end
' "$fixture/auth.json" > "$stage/mutated-cursor.json"
if jq -ec "${args[@]}" --slurpfile auth "$stage/mutated-cursor.json" --slurpfile wrong "$fixture/wrong.json"     -f score.jq "$stage/finite-packet.json" > "$stage/mutated-cursor.out" 2> "$stage/mutated-cursor.stderr"; then
  echo 'Independent grader accepted a fabricated incoming cursor after an authentic entry' >&2
  exit 1
fi
grep -F 'raw cursor or persisted cursor disagrees' "$stage/mutated-cursor.stderr"   >> "$stage/finite-corruption.check"

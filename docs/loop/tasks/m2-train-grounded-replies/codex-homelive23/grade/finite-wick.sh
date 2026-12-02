#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?run root}")
stage=$(realpath "${2:?new finite check directory}")
fixture="$root/writer/finite"
cd "$root/grade"
cmp "$fixture/predecessor.json" "$fixture/handoff.json"
jq -c --slurpfile input "$fixture/input.json" '
  ($input[0].rows|INDEX(.id)) as $strict |
  [.[]|. as $row|.prompt as $p|
    (first(range(4;($p|length)-6)|select($p[.:.+6]==[201,35,560,652,714,28])))+6 as $a |
    (first(range($a;($p|length))|select($p[.]==1))) as $b |
    ($b+5) as $lo | (($p|length)-6) as $hi |
    $strict[.id] as $s |
    {id,prompt,assistant:[$a,$b],current_user:[$lo,$hi],
     sources:{home:[$s.home_entry_start,(first(range($s.home_entry_start;$hi)|select($p[.]==16)))],
       job:[$s.job_entry_start,(first(range($s.job_entry_start;$a)|select($p[.]==16)))]},
     terminal:"home",gold:.baseline.reply,copy_sources:[],home_offset:null,
     auth_address:(first(range($a;$b)|select($p[.]==2097))),
     rival_addresses:[range($lo;$hi)|select($p[.]==2097)]}]
' "$fixture/handoff.json" > "$stage/finite-packet.json"

args=(--slurpfile prior "$fixture/predecessor.json" --slurpfile baseline "$fixture/handoff.json"
      --slurpfile auth "$fixture/auth.json")
jq -ec "${args[@]}" --slurpfile wrong "$fixture/wrong.json" -f score.jq "$stage/finite-packet.json" > "$stage/finite-joined.json"
jq -ec '
  [.[] | .rows.auth[] | .event | select(.applied)] as $approved |
  [.[] | .rows.wrong[] | .event | select(.status=="wrong_address")] as $refused |
  {rows:length,approved:($approved|length),refused:($refused|length),
   approved_pair:([$approved[]|select(.boundary=="pair_release")]|length),
   approved_repeated:([$approved[]|select(.boundary=="repeated_job_release")]|length),
   approved_when_no_native_emit:([$approved[]|select(.native==null)]|length),
   native_eos_preserved:([.[]|.rows.auth[]|.event|select(.status=="native_eos")]|length)} |
  select(.rows==18 and .approved==.refused and .approved_pair>0 and .approved_repeated>0 and
    .approved_when_no_native_emit>0)
' "$stage/finite-joined.json" > "$stage/finite-provenance.json"

jq -c '
  (first(to_entries[] | . as $row | .value.baseline.passes|to_entries[] |
    select(.value.role_handoff.pending_action.home_live.status=="wrong_address") | [$row.key,.key])) as [$r,$p] |
  .[$r].baseline.passes[$p].role_handoff.pending_action.home_live |= (.expected_source=.proposed_source)
' "$fixture/wrong.json" > "$stage/mutated-foil.json"
if jq -ec "${args[@]}" --slurpfile wrong "$stage/mutated-foil.json" -f score.jq "$stage/finite-packet.json" \
    > "$stage/mutated-foil.out" 2> "$stage/mutated-foil.stderr"; then
  echo 'Independent grader accepted a same-token rival rebadged as the assistant source' >&2
  exit 1
fi
grep -F 'assistant source, same-token rival, authenticator or preserved EOS disagrees' \
    "$stage/mutated-foil.stderr" > "$stage/finite-corruption.check"

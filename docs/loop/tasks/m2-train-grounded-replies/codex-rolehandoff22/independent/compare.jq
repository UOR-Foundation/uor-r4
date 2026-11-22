def assert($ok;$message): if $ok then . else error($message) end;
def index_arms:
  map({key:.[0].arm,value:INDEX(.id)})|from_entries;
index_arms as $all |
($all["first-stored"]|keys) as $ids |
assert(all($all[];keys==$ids);
  "same unique strict rows in every arm") |
[
  $ids[] as $id |
  ($all|with_entries(.value=.value[$id])) as $a |
  $a["first-stored"] as $base |
  assert(all($a[];all(.phases[];. as $phase |
    $base.phases[0].opening.reader==$phase.opening.reader and
    (if $base.phases[$phase.number]==null then true
     else $base.phases[$phase.number].opening.rows==$phase.opening.rows end) and
    (if $phase.opening.chosen.empty then true
     else any($base.phases[0].opening.rows[]; .form==$phase.opening.chosen.form and
      {entry,right,wrong}==$phase.opening.chosen_support) end)));
    "initial reader drift or stored row evidence altered by an arm for "+$id) |
  assert(($a["home-handoff"].phases|map(.reply,.terminal,.number))==($base.phases|map(.reply,.terminal,.number)) and
    all($a["home-handoff"].phases[];.handoff.home_entry==null and .handoff.release==null);
    "the handoff-only cell should stay dormant behind a stored job opener for "+$id) |
  assert(all($a["handoff-wrong"].phases[];
    .opening.selected=="home" and .handoff.home_entry.same_token==true and .handoff.home_entry.span==null);
    "wrong physical source should carry the same token and stay rejected for "+$id) |
  assert(($a["handoff-bad-key"].phases|map(.reply,.terminal,.number))==
      ($a["role-handoff"].phases|map(.reply,.terminal,.number)) and
    all($a["handoff-key"].phases[]; . as $key |
      if $key.handoff.release==null then true else
        ($a["role-handoff"].phases[$key.number] // null) as $live |
        if $live==null then $key.number==1 else
          $key.handoff.home_reads==$live.handoff.home_reads and
          ($key.handoff.release.lookup|del(.outcome))==($live.handoff.release.lookup|del(.outcome)) and
          $key.reply[:$key.handoff.release.index]==$live.reply[:$key.handoff.release.index] and
          $key.handoff.release.ladder==$live.handoff.release.ladder
        end
      end);
    "saved key must preserve the live query, preceding tape and fallback candidate for "+$id) |
  ($a|with_entries(.value=.value.phases[-1])) as $p |
  {stratum:$base.stratum,wording:$base.wording,desired:$base.desired,ending:$base.ending,fourth:$base.fourth,
   pair:$base.pair,id:$id,old_vs_eligible_open:($p["first-stored"].opening.selected!=$p["role-eligible"].opening.selected),
   only_vs_both_reply:($p["role-eligible"].reply!=$p["role-handoff"].reply),
   both_live_miss:($p["role-handoff"].handoff.release!=null and $p["role-handoff"].handoff.release.job_selected==false),
   home_control_address:($p["handoff-home"].handoff.home_entry.span!=null),
   home_control_released:($p["handoff-home"].handoff.release!=null),
   wrong_control_rejected:($p["handoff-wrong"].handoff.home_entry.status=="wrong_address"),
   key_won:($p["handoff-key"].handoff.key_recovery.status=="consumed"),
   bad_key_rejected:($p["handoff-bad-key"].handoff.key_recovery.status=="pending_role_mismatch"),
   key_then_job:($p["handoff-key"].handoff.job_period!=null),
   bad_key_then_job:($p["handoff-bad-key"].handoff.job_period!=null)}
] as $rows |
{rows:($rows|length),groups:($rows|group_by([.stratum,.wording,.desired])|
  map((.[0]|{stratum,wording,desired})+{rows:length,
   counts:(map(del(.stratum,.wording,.desired,.ending,.fourth,.pair,.id))|
     map(to_entries[])|group_by(.key)|map({key:.[0].key,value:(map(select(.value))|length)})|from_entries)}))}

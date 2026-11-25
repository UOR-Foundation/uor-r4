include "frame";
def minima($tokens; $class; $map):
  ([$tokens[]|$map[.][$class]]|min);
def vote($tokens; $map):
  minima($tokens;0;$map) as $defer | minima($tokens;1;$map) as $take |
  {distances:[$defer,$take], target:(if $defer==$take then null elif $defer<$take then 0 else 1 end)};
def analyze($turn; $bank; $case; $n):
  $bank.distances as $map |
  instruction($turn;$bank.signatures) as $frame |
  vote($frame.ids;$map) as $v |
  $turn.role_action_trace.routing.admission as $served |
  if $verify and ($served.target!=$v.target or ($v.target!=null and ($served.distance!=$v.distances[$v.target] or $served.votes!=$bank.votes[$v.target])))
    then error($case+" turn "+($n|tostring)+": reconstructed admission differs from ordinary trace") else . end |
  {target:$v.target,distances:$v.distances,window_count:($frame.ids|length),ids:$frame.ids,
   minima:[range(0;2) as $class | [$frame.ids[]|select($map[.][$class]==$v.distances[$class])]|unique]};
def count(test): map(select(test))|length;
($distance[0]) as $bank | $bank.distances as $map |
(INDEX($ref[0][];.id)) as $refs |
[$raw[] | .id as $id | $refs[$id] as $refrow |
  .record.turns as $turns |
  {id:$id,pair:$refrow.admission_pair,label:$refrow.admission,kind:$refrow.kind,family:$refrow.family,
   early:analyze($turns[0];$bank;$id;0),decision:(if $turns[1]!=null then analyze($turns[1];$bank;$id;1) else null end)}] as $rows |
($rows | map(select(.pair!=null)) | group_by(.pair) |
  map((map(select(.label=="take"))|.[0]) as $p | (map(select(.label=="defer"))|.[0]) as $n |
    ($p.decision.target) as $t |
    {pair:$p.pair,positive:$p.id,negative:$n.id,family:$p.family,
     targets:[$t,$n.decision.target],minima:[$p.decision.distances,$n.decision.distances],
     common_exact_tokens:([range(0;2) as $class |
       [$p.decision.minima[$class][] | . as $token |
         select($map[$token][$class]==0 and ($n.decision.minima[$class]|index($token)))]]),
     shared_winners:(if $t!=null and $t==$n.decision.target then
       [$p.decision.minima[$t][] | . as $token | select($n.decision.minima[$t]|index($token))]
       else [] end)} |
    . as $pair |
    ($pair.shared_winners | map(. as $token |
      {id:$token,without:([$p,$n]|map(vote((.decision.ids|map(select(.!=$token)));$map)))})) as $remove |
    . + {without_shared_token:$remove})) as $pairs |
{rows:($rows|length),reached:($rows|count(.decision!=null)),
 empty:($rows|count(.decision.window_count==0)),
 equal_distance_nonempty:($rows|count(.decision.window_count>0 and .decision.target==null)),
 first_turn_empty:($rows|count(.early.window_count==0)),
 first_turn_equal_distance_nonempty:($rows|count(.early.window_count>0 and .early.target==null)),
 paired:{issued:($pairs|length),shared_winner:($pairs|count(.shared_winners!=[])),
   same_strict_target:($pairs|count(.targets[0]!=null and .targets[0]==.targets[1])),
   same_class_distances:($pairs|count(.minima[0]!=null and .minima[0]==.minima[1])),
   changed_after_removing_one_shared_type:($pairs|count(any(.without_shared_token[];
     .without[0].target!=.without[1].target))),
   changed_either_after_removing_one_shared_type:($pairs|count(. as $pair | any(.without_shared_token[];
     .without[0].target!=$pair.targets[0] or .without[1].target!=$pair.targets[1])))},
 pairs:$pairs,decisions:$rows}

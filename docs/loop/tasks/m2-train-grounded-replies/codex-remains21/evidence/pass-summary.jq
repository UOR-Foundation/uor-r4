def hist: group_by(.)|map({key:(.[0]|tostring),value:length})|from_entries;
($grades[0].rows|INDEX(.id)) as $g |
[.[] as $p | $g[$p.id] as $r | ["baseline","correct","swapped"][] as $arm |
  (if $arm=="baseline" then "baseline" else $r[($arm+"_state")] end) as $a |
  $p[$a].passes[] as $pass | $pass.form_lookup as $l |
  {arm:$arm,intent:$r.intent,wording:$r.wording,discarded:$pass.discarded,
   through_period:($pass.reply[:$r.boundary]==$r.gold[:$r.boundary]),
   exact:($pass.reply==$r.gold),outcome:($l.outcome//"unreached"),already_missed:$l.missed_before,
   next_id:(if $l!=null then $pass.reply[$l.index] else null end),
   correct_next:($pass.reply[:($r.boundary+1)]==$r.gold[:($r.boundary+1)])}] |
group_by([.arm,.intent,.wording,.discarded])|map({arm:.[0].arm,intent:.[0].intent,wording:.[0].wording,discarded:.[0].discarded,
  n:length,through_period:(map(select(.through_period))|length),exact:(map(select(.exact))|length),
  correct_next:(map(select(.correct_next))|length),outcomes:(map(.outcome)|hist),
  next_token:(map(.next_id)|hist),missed_before_lookup:(map(select(.already_missed))|length)})

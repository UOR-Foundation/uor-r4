def require($v;$m): if $v then . else error($m) end;
def freq(f):map(f)|group_by(.)|map({v:.[0],n:length});
($base[0]|INDEX(.id)) as $by |
[.[] as $r|$by[$r.id] as $b|
 require($b.id==$r.id and $b.prompt==$r.prompt and $b.baseline.form_route==$r.baseline.form_route;"row or frozen form route drift")|
 $r.baseline.passes[0] as $p|$b.baseline.passes[0] as $old|
 $old.job_carry.restore_lookup.index as $k|
 require($p.job_carry.restore_lookup.index==$k;"first-pass restore moved")|
 if $k==null then
  require($r.baseline.reply==$b.baseline.reply and $r.baseline.steps==$b.baseline.steps and $p.steps==$old.steps;"ungated writer changed")|
  {id:$r.id,gate:null}
 else
  require($k>0 and $p.steps[$k-1].emitted==16 and $p.steps[:$k]==$old.steps[:$k] and
    $p.steps[:$k]==$b.baseline.passes[0].steps[:$k] and
    [$p.miss_events[]|select(.index<$k)]==[$old.miss_events[]|select(.index<$k)];"incoming native steps or retry changed")|
  ($p.steps[$k]//{}) as $s|($old.steps[$k]//{}) as $z |
  {id:$r.id,gate:$k,first_prefix_steps:$k,same_emission:([$s.emitted,$s.source]==[$z.emitted,$z.source]),
   same_following_steps:($p.steps[$k+1:]==$old.steps[$k+1:]),retained:$p.discarded|not,
   before:[$z.emitted,$z.source],after:[$s.emitted,$s.source]}
 end] as $rows |
 {count:($rows|length),unreached_invariant:([$rows[]|select(.gate==null)]|length),
 reached:([$rows[]|select(.gate!=null)]|{n:length,verified_prefix_steps:(map(.first_prefix_steps)|add),changes:freq([.before,.after]),
  if_same_emission:([.[]|select(.same_emission)]|freq(.same_following_steps)),retained:freq(.retained)})}

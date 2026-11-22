def ensure($ok;$msg): if $ok then . else error($msg) end;
def freq(f): map(f)|group_by(.)|map([.[0],length]);
($base[0]|INDEX(.id)) as $stock|($grades[0].rows|INDEX(.id)) as $g |
[.[] as $r|$stock[$r.id] as $b |$g[$r.id] as $m|$b.baseline.passes[0] as $old |$r.baseline.passes[0] as $p |
 $old.third_period.original_lookup.index as $k|
 ($k!=null and $old.third_period.actual_token==617 and $old.reply[$k:$k+3]==[617,2097,315]) as $opened|
 ($m.home_span[1]-$m.home_span[0]+1) as $width|($k+3) as $v|
 (if $opened then $old.reply[$v:$v+$width]==$r.prompt[$m.home_span[0]:$m.home_span[1]+1] else false end) as $matched|
 (if ($opened|not) then ($old.steps|length)
  elif $arm=="base" then ($old.steps|length)
  elif $arm=="eos" then (if $matched then $v+$width else ($old.steps|length) end)
  else $v end) as $unchanged|
 ensure($r.prompt==$b.prompt and $r.baseline.form_route==$b.baseline.form_route and $p.third_period==$old.third_period and
   $p.steps[:$unchanged]==$old.steps[:$unchanged] and
   [$p.miss_events[]|select(.index<$unchanged)]==[$old.miss_events[]|select(.index<$unchanged)];"upstream step or witness drift: "+$r.id)|
 (($old.steps|length)==$unchanged and (($opened|not) or $arm=="base" or ($arm=="eos" and ($matched|not)))) as $locked|
 ensure(($locked|not) or ($b.baseline.steps==$r.baseline.steps and $b.baseline.reply==$r.baseline.reply and ($b.baseline.passes|length)==($r.baseline.passes|length));"ungated returned reply changed")|
 {opened:$opened,matched:$matched,unchanged:$unchanged,locked:$locked,
  changed_first_ids:($p.reply!=$old.reply),changed_returned:($b.baseline.reply!=$r.baseline.reply),
  changed_retry:(($b.baseline.passes|length)!=($r.baseline.passes|length))}]|
 {rows:length,prefix_steps:(map(.unchanged)|add),fully_locked:(map(select(.locked))|length),opened:(map(select(.opened))|length),
  changed_first_ids:(map(select(.changed_first_ids))|length),changed_returned:(map(select(.changed_returned))|length),changed_retry:(map(select(.changed_retry))|length)}

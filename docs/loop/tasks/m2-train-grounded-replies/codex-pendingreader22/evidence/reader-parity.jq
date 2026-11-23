def hist: group_by(.)|map({value:.[0],n:length});
. as [$n,$r,$t,$f]|
if (map(keys)|unique|length)!=1 then error("raw case census") else . end|
[$n|keys[] as $id|$n[$id] as $native|$r[$id] as $reader|
 $reader.attempts[] as $p|($native.attempts|map(select(.lane==$p.lane))|first) as $b|
 $p.reader as $v|$p.opportunity.index as $i|
 (if $v.bit==null then $native elif $v.bit then $t[$id] else $f[$id] end) as $control|
 ($control.attempts|map(select(.lane==$p.lane))|first) as $c|
 {id:$id,lane:$p.lane,read:$v.status,bit:$v.bit,opportunity:$i,choice:$p.branch,
  same_prompt:($native.prompt==$reader.prompt),same_lane:($b!=null and $c!=null),
  same_native_evidence:($p.native==$b.native and $p.inference==$b.inference),
  same_prefix:($p.prefix==$b.prefix),same_opening:($p.first_role==$b.first_role),same_terminal_input:($p.terminal_input==$b.terminal_input),
  same_gate:($p.opportunity==$b.opportunity and $p.actual_period==$b.actual_period),
  receipt:($v!=null and $p.intervention==null and
   (if $i==null then $v.consumption==null else $v.consumption!=null and $v.consumption.index==$i and
     $v.consumption.consumed_bit==$v.bit and $p.actual_period.source!=null and $p.actual_period.emitted==16 and
     $p.actual_period.index==$i-1 and $p.actual_period.source==$p.opportunity.second_period.source end)),
  same_as_used_policy:($c.branch==$p.branch and $c.full_steps==$p.full_steps)}] as $rows|
 {attempts:($rows|length),opportunities:($rows|map(select(.opportunity!=null))|length),
 cases:($rows|map(.id)|unique|length),decisions:($rows|map([.read,.bit,.choice])|hist),
 disagreements:[$rows[]|select((.same_prompt and .same_lane and .same_native_evidence and .same_prefix and .same_opening and
 .same_terminal_input and .same_gate and .receipt and .same_as_used_policy)|not)]}

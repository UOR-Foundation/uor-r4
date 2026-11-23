def hist:group_by(.)|map({value:.[0],n:length});
. as [$native,$t,$f]|if ([$native,$t,$f]|map(keys)|unique|length)!=1 then error("different raw case IDs") else . end|
[[$t,true],[$f,false]]|map(. as [$forced,$bit]|
 [$native|keys[] as $id|.[$id] as $n|$forced[$id] as $c|
  $c.attempts[] as $p|($n.attempts|map(select(.lane==$p.lane))|first) as $prior|
  $p.intervention.consumption as $s|$p.opportunity.index as $i|
 {id:$id,lane:$p.lane,available:$i,consumed:$s.consumed_bit,choice:$p.branch,
  same_prompt:($n.prompt==$c.prompt),same_lane:($prior!=null),same_attempt_count:(($c.attempts|length)==($n.attempts|length)),
  native_clean:($prior.intervention==null and $prior.inference.bit==$prior.native),
  same_prefix:($prior.prefix==$p.prefix),same_gate:($prior.opportunity==$p.opportunity),same_opening:($prior.first_role==$p.first_role),
  same_intake:($prior.inference==$p.inference and $prior.native==$p.native),same_terminal_input:($prior.terminal_input==$p.terminal_input),
  correct_receipt:($p.intervention.forced_bit==$bit and
   (if $i==null then $s==null else $s.index==$i and $s.native_bit==$p.native and $s.consumed_bit==$bit
      and $p.actual_period=={index:($i-1),emitted:16,source:$p.opportunity.second_period.source}
      and $p.actual_period.source!=null and $p.opportunity.second_period.index==$i-1 end))}] as $rows|
 {force:$bit,attempts:($rows|length),opportunities:($rows|map(select(.available!=null))|length),
  physical_consumptions:($rows|map(select(.correct_receipt and .available!=null))|length),branches:($rows|map(.choice)|hist),
  disagreements:[$rows[]|select((.same_prompt and .same_lane and .same_attempt_count and .native_clean and .same_prefix and .same_gate and .same_opening and .same_intake and .same_terminal_input and .correct_receipt)|not)]})

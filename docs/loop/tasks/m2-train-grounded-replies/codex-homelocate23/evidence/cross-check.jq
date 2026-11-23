def literal: if .==null then null else [.index,.expected,.actual] end;
def physical: if .==null then null else [.index,.expected,.actual,.expected_source,.actual_source] end;
($grade[0]|INDEX(.id)) as $g |
[.[][] as $r| $g[$r.id].rows[$r.arm] as $list |
 (if $list==[] and $r.passes==[] then [null] else [range(0;([$list,$r.passes]|map(length)|max))] end)[] as $i |(if $i==null then null else $r.passes[$i] end) as $x|(if $i==null then null else $list[$i] end) as $y |
 {id:$r.id,arm:$r.arm,phase:$i,
  ok:(if $i==null then ($r.admitted==false and $g[$r.id].rows[$r.arm]==[]) else $y!=null and $x!=null and $x.exact==$y.literal_exact and $x.physical==$y.physical_exact and $x.terminal==$y.terminal and
      $x.wrong==($y.literal_first_wrong|literal) and $x.physical_wrong==($y.physical_first_wrong|physical) end)}] |
{actual_attempts:(map(select(.phase!=null))|length),pre_generation_rows:(map(select(.phase==null))|length),disagreements:map(select(.ok|not))}

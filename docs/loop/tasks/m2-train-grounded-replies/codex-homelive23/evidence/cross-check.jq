def literal: if .==null then null else [.index,.expected,.actual] end;
def physical: if .==null then null else [.index,.expected,.actual,.expected_source,.actual_source] end;
($grade[0]|INDEX(.id)) as $g |
[.[][] as $r| $g[$r.id].rows[$r.arm] as $list |
 range(0;([$list,$r.passes]|map(length)|max)) as $i |$r.passes[$i] as $x|$list[$i] as $y |
 {id:$r.id,arm:$r.arm,phase:$i,
  ok:($y!=null and $x!=null and $x.exact==$y.literal_exact and $x.physical==$y.physical_exact and $x.terminal==$y.terminal and
      $x.wrong==($y.literal_first_wrong|literal) and $x.physical_wrong==($y.physical_first_wrong|physical))}] |
{attempts:length,disagreements:map(select(.ok|not))}

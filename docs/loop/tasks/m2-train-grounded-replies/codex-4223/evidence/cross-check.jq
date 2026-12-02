def literal: if . == null then null else [.index,.expected_token,.actual_token] end;
def physical: if . == null then null else [.index,.expected_token,.actual_token,.expected_source,.actual_source] end;
($grade[0]|INDEX(.id)) as $g|
[.[][] as $r|
 $g[$r.id].scores[$r.arm] as $s | $s.attempts as $a |
 {id:$r.id,arm:$r.arm,count:($r.passes|length),
 agrees:($s!=null and $s.attempt_count==($r.passes|length) and
    all(range(0;$s.attempt_count);. as $i | $r.passes[$i] as $p|$a[$i] as $q|
      $p.terminal==$q.terminal and $p.exact==$q.literal_exact and $p.physical==$q.physical_exact and
      $p.wrong==($q.literal_first_wrong|literal) and $p.physical_wrong==($q.physical_first_wrong|physical)))}] |
{arm_rows:length,attempts:(map(.count)|add),abstentions:map(select(.count==0))|length,disagreements:map(select(.agrees|not))} |
if .disagreements==[] then . else error("source/first-error disagreement: "+(.disagreements[:3]|tostring)) end

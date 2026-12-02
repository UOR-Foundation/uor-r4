def mismatch: if .==null then null else [.index,.expected_token,.actual_token] end;
def physical: if .==null then null else [.index,.expected_token,.actual_token,.expected_source,.actual_source] end;
($grade[0]|INDEX(.id)) as $g |
map(. as $r|$g[.id] as $w |
 {id,attempts:(.passes|length),
  agrees:(($r.passes|length)==($w.attempts|length) and all(range(0;($r.passes|length));. as $i|
   $r.passes[$i] as $p|$w.attempts[$i] as $a|
   $p.terminal==$a.terminal and $p.physical==$a.physical_exact and $p.exact==$a.literal_exact and
   $p.wrong==($a.literal_first_wrong|mismatch) and $p.physical_wrong==($a.physical_first_wrong|physical)) )}) |
{rows:length,attempts:map(.attempts)|add,disagreements:map(select(.agrees|not))} |
if (.rows!=($grade[0]|length)) or .disagreements!=[] then error("independent graders disagree: "+(.disagreements[:3]|tojson)) else . end

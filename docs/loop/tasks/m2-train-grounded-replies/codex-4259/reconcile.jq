def wrong: if .==null then null else [ .offset,.expected,.actual ] end;
def primary: [.exact,.stop,.steps,(.wrong|wrong)];
def independent: [.exact,.stop,.steps,(.first_wrong|wrong)];
def agrees($a;$b):
  if $b.reached then
    $a.reached and ($a.retry==($b.retry!=null)) and
    ($a.first|primary)==($b.first|independent) and ($a.returned|primary)==($b[$b.returned]|independent)
  else
    ($a.reached|not) and ($a.retry|not) and ($a.first.exact|not) and ($a.returned.exact|not)
  end;
($other|INDEX(.id)) as $by |
if length!=($by|length) or (map(.id)|sort)!=($other|map(.id)|sort) then error("case identity") else
  {checked:length,failures:[.[] as $a|select(agrees($a;$by[$a.id])|not)|$a.id]} end

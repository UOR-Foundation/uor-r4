def firststep($s):
  {token:$s.words[-1],form:$s.words[2],source:($s.words[-2]|if .==4294967295 then null else . end),
  available_home:([($s.held_rows//[])[] | . as $row | .slots[] |select(.token==617 and .right>=2)
       | {form:$row.form,empty:$row.empty,branch:$row.branch,right,wrong}]|unique),
  available_job:([($s.held_rows//[])[] | .slots[]|select(.token==2997 and .right>=2)]|length)};
($raw|INDEX(.id)) as $out | [.[] as $r | $out[$r.id].record.turns[1] as $turn |
  $turn.question_reader_trace as $t | ($t.retry // $t.first) as $ret |
  {id:$r.id,pair:$r.pair,role:$r.role,wording:$r.wording,order:$r.order,swapped:$r.swapped,
   forms:$t.forms,retry:($t.retry!=null),first:firststep($t.first[0]),retained:firststep($ret[0])}]

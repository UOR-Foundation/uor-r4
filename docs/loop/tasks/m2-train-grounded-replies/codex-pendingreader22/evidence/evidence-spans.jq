def hist: group_by(.)|map({value:.[0],n:length});
def span($q;$c;$s):
 if $s==null then null else
 ($q[$s.token_start:$s.token_end]) as $ids|
 ($ids|map($pieces[0][.])) as $bytes|
 ($s.token_start >= $c.current_user_start and $s.token_end <= $c.current_user_end and
  $s.token_end>$s.token_start and $ids==$s.token_ids and $s.byte_start>=$c.byte_start and $s.byte_end<=$c.byte_end and
  $s.byte_start<$s.byte_end) as $valid|
 (($bytes|add)[$s.byte_first_in_token:(($bytes|add|length)-($bytes[-1]|length)+$s.byte_end_in_last_token)]|implode) as $text|
 {tokens:[$s.token_start,$s.token_end],text:$text,valid:$valid} end;
($manifest[0]|INDEX(.id)) as $m|
[.[] as $r|$m[$r.id] as $row|$r.baseline.passes[]|.role_handoff.pending_action.reader_inference as $v|
 {id:$r.id,family:$row.repeat_wording,variant:$row.variant,owed:$row.owed,
  phrase:$row.repeat_instruction,bit:$v.bit,status:$v.status,intake:$v.clause.status,
  evidence:([("verb","object","negator","count","scope") as $key|{key:$key,value:span($r.prompt;$v.clause;$v[$key])}]|from_entries)}] as $rows|
 {attempts:($rows|length),spans:([$rows[]|.evidence[]|select(.!=null)]|length),
 invalid:[$rows[]|select(any(.evidence[];.!=null and (.valid|not)))],
 traces:[$rows|group_by([.family,.variant,.owed,.bit,.status,.phrase,(.evidence|map_values(.text))])[]|
 {n:length,family:first.family,variant:first.variant,owed:first.owed,phrase:first.phrase,bit:first.bit,status:first.status,
 sample_id:first.id,sample_spans:first.evidence}]}

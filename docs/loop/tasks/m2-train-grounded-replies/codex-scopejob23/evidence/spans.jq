def leaves:
 paths(objects) as $p|getpath($p) as $s|
 select(($s|has("token_ids")) and ($s|has("byte_first_in_token")))|{key:($p|map(tostring)|join(".")),s:$s};
def decode($q;$f;$full):
 .s as $s|($q[$s.token_start:$s.token_end]) as $ids|($ids|map($pieces[0][.])) as $ts|
 (($ts|add)//[]) as $bytes|
 ($bytes[$s.byte_first_in_token:(($bytes|length)-($ts[-1]|length)+$s.byte_end_in_last_token)]) as $fragment|
 {key,text:($fragment|implode),tokens:[$s.token_start,$s.token_end],
  valid:($s.token_start>=$f[0] and $s.token_end<=$f[1] and $s.token_start<$s.token_end and $s.token_ids==$ids
    and $s.byte_first_in_token>=0 and $s.byte_end_in_last_token<=($ts[-1]|length)
    and ($fragment|length)>0 and $s.byte_start>=0 and $s.byte_end<=($full|length) and $full[$s.byte_start:$s.byte_end]==$fragment)};
($annotations[0]|INDEX(.id)) as $a|($refs[0]|INDEX(.id)) as $g|
[.[] as $row|$a[$row.id].current_user.token_range as $f|$g[$row.id] as $r|
 ($row.prompt[$f[0]:$f[1]]|map($pieces[0][.])|add) as $full|
 $row.baseline.passes[]|.role_handoff.pending_action.reader_inference as $v|
 {id:$row.id,family:$r.repeat_wording,scope:$r.scope_wording,job:$r.job_wording,location:$r.location,owed:$r.owed,
  bit:$v.bit,status:$v.status,scope_receipt:$v.scope_evidence.status,reference_receipt:$v.job_reference_evidence.status,
  operands:[$v|leaves|decode($row.prompt;$f;$full)]}] as $rows|
 {attempts:($rows|length),spans:([$rows[].operands[]]|length),invalid:[$rows[]|select(any(.operands[];.valid|not))],
 witnesses:[$rows|group_by([.family,.scope,.job,.location,.owed,.status,.scope_receipt,.reference_receipt,.bit])[]|
 {count:length,receipt:first}]}

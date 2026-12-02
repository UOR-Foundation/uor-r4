def compact_error($wrong):
  if $wrong==null then null else [$wrong.offset,$wrong.expected,$wrong.actual] end;
($primary[0]|INDEX(.id)) as $other |
[.[] as $row | $other[$row.id] as $p |
 $row.phases | to_entries[] | .key as $phase | .value as $v | $p.passes[$phase] as $w |
 ($v | [ .exact,compact_error(.error),.terminal,.reply,
    .first_physical,(.sentences[1].physical==true),(.sentences[2].text==true),(.sentences[2].physical==true),
    .three_text ]) as $independent |
 ($w | [ .exact,.wrong,.terminal,.reply,.first.authenticated,.second.authenticated,.third_job,
    .third.authenticated,.prebranch_ok ]) as $primary_result |
 select($independent!=$primary_result or ($row.phases|length)!=($p.passes|length)) |
 {id:$row.id, phase:$phase, independent:($independent|del(.[3])), primary:($primary_result|del(.[3]))}]

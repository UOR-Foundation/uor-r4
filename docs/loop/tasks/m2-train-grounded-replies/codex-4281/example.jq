# Examples are the first fresh false TAKE and first false DEFER with returned token divergence in frozen enrollment order.
def occurrence($u;$w):
  if $w==null then null else {text:(" "+$u)[$w.bytes.start:$w.bytes.end],bytes:$w.bytes,tokens:$w.tokens} end;
def retained($g): {disposition:$g.bound.status,attempt:$g.first.first_wrong,returned:$g.returned.first_wrong,stop:$g.returned.stop,
    first_original_copy:$g.returned.first_original_copy,retry:$g.retry,steps:$g.second_turn};
INDEX($references[0][];.id) as $refs | INDEX($after[0][];.id) as $other |
INDEX($controls[];.id) as $truth | INDEX($selected[]|select(.arm=="scope");.id) as $chosen |
[("take","defer") as $expect |
  first($before[0][]|select(.expected_scope==$expect and .returned.first_wrong!=null and
    .bound.status==(if $expect=="take" then "defer" else "take" end))) as $b |
  $other[$b.id] as $c | $refs[$b.id] as $r | $r.turns[1] as $u | $chosen[$b.id] as $s |
  $truth[$b.id].record.turns[1].role_action_trace.bound_instruction.binding as $gold |
  if $c.id!=$b.id or $s.id!=$b.id or $gold==null or $b.genuine_history!=true or $c.genuine_history!=true then error("missing case/real history")
  else {id:$b.id,prompt:$u,desired_scope:$expect,
    true_sources:([$gold.affirmed,$gold.excluded,$gold.referenced]|map(occurrence($u;.))),
    selected_sources:($s.native.selections[0].witnesses|map(occurrence($u;.))),
    baseline:retained($b),candidate:retained($c)} end]

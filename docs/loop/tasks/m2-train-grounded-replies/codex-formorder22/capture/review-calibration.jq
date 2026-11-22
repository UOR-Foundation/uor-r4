def ensure($ok;$msg): if $ok then . else error($msg) end;
[.[] as $row | $row.baseline.passes[] as $pass |
 $pass.form_order.event as $event |
 [$event.rows[] | select(.swapped)] as $swapped |
 ensure($pass.form_order.mode=="reversed" and ($swapped|length)==1 and $event.touched;"missing one physical swap") |
 $swapped[0] as $r |
 $r.pair as [$ptr,$lit] |
 ($r.prior|INDEX(.slot)) as $before |
 ($r.effective|INDEX(.slot)) as $after |
 $before[$ptr|tostring] as $a |
 $before[$lit|tostring] as $b |
 $after[$lit|tostring] as $new_pointer |
 $after[$ptr|tostring] as $new_literal |
 ensure($a.entry==[2,7,0,0,0] and $b.entry==[1,0,0,0,1541] and
   [$a.right,$a.wrong,$a.token,$a.source]==[$new_pointer.right,$new_pointer.wrong,$new_pointer.token,$new_pointer.source] and
   [$b.right,$b.wrong,$b.token,$b.source]==[$new_literal.right,$new_literal.wrong,$new_literal.token,$new_literal.source];
   "entry evidence or named token changed") |
 ensure($event.winner.entry==$a.entry and $event.emitted_token==$a.token and
   $event.emitted_source==$a.source and $row.prompt[$a.source]==$a.token and
   $a.source==($row.prompt|length)-8;"pointer remained selected without reproducing address") |
 {retry:$pass.empty_read,distinct_ids:($a.token!=$b.token),pointer_id:$a.token}
] |
ensure(length==192;"incomplete calibration") |
{passes:length,retry:([.[]|select(.retry)]|length),distinct_ids:([.[]|select(.distinct_ids)]|length),
 terminal_pointer_tokens:(group_by(.pointer_id)|map({id:.[0].pointer_id,passes:length})),physical_pointer_wins:length}

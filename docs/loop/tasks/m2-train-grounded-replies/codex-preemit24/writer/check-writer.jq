def ensure($x;$why): if $x then . else error($why) end;
def second: .baseline.passes[1];
def firstpass: .baseline.passes[0];
def restored($p;$oracle):
 ($p|del(.preemit,.terminal_swap)) as $actual |
 if [$p.preemit.site,$p.preemit.selected]==["restore","stop"] then
   ([$actual.source_finish|.selected,.effective,.operator_only]==[null,null,null]) and
   ([$oracle.source_finish|.selected,.effective,.operator_only]|all(.[];type=="object")) and
   ($actual|del(.source_finish.selected,.source_finish.effective,.source_finish.operator_only))==
   ($oracle|del(.source_finish.selected,.source_finish.effective,.source_finish.operator_only))
 else $actual==$oracle end;
def refusal($row;$stock;$status):
 ($row|second) as $p | $p.preemit as $e | ($stock|second) as $s | $e.index as $k |
 $e.status==$status and ($e.emitted|not) and $e.selected==null and $e.row_form==null and
 $e.row_source==null and $e.row_token==null and $e.candidate==$s.terminal_swap.effective and
 $e.index==$s.terminal_swap.index and $e.site==$s.terminal_swap.site and
 $e.incoming_cursor==$s.steps[$k].incoming_cursor and $p.terminal_swap==$s.terminal_swap and
 $p.steps==$s.steps[:$k] and $p.reply==$s.reply[:$k] and $row.baseline.reply==$p.reply and
 $p.terminal=="preemit_abstained" and $p.exhaustion==null and $p.reply[-1]==16 and
 ($p.terminal_check.complete|not) and $p.terminal_check.status=="unverified" and
 $p.terminal_check.executed==null and ($p.mismatch_retry.retry|not) and
 ($p.mismatch_retry.exhausted_before_eos|not) and ($row.baseline.passes|length)==2;
($refs[0]|INDEX(.id)) as $ref | ($gold[0]|INDEX(.id)) as $gs | ($design[0]|INDEX(.id)) as $d | . as $all |
ensure(all(.[];length==8);"size") |
[range(0;8) as $i | [$all[]|.[$i]] as [$clean,$stock,$yes,$wrong,$shift,$missing,$invalid,$oracle] |
 $clean.id as $id | $d[$id] as $row | $gs[$id] as $gold |
 ($design[0][]|select(.pair==$row.pair and .id!=$id)|.id) as $mate |
 ($yes|second) as $p | $p.preemit as $e | $e.index as $k | ($stock|second) as $s |
 ensure(all($all[];.[$i].id==$id);"id") |
 ensure(($clean|firstpass|has("preemit")|not) and all([$yes,$wrong,$shift,$missing,$invalid][];firstpass==($stock|firstpass));"first pass changed") |
 ensure($e.status=="selected" and $e.selected==$row.stop and $e.candidate==$s.terminal_swap.effective and
   $e.selected!=$e.candidate and $e.live==$e.offered and $e.live.action==$e.selected and
   $e.live.token_ids==$yes.prompt[$e.live.token_start:$e.live.token_end] and
   $e.live.token_start>=$ref[$id].terminal_bounds[0] and $e.live.token_end<=$ref[$id].terminal_bounds[1] and $e.live.role_start==$ref[$id].current_user[0] and
   $e.emitted and $p.steps[:$k]==$s.steps[:$k] and
   [$e.row_form,$e.row_token,$e.row_source]==[$p.steps[$k].form,$p.steps[$k].emitted,$p.steps[$k].source] and
   $p.terminal_check.status=="match" and $p.terminal=="eos" and $yes.baseline.reply==$gold.gold and
   $p.terminal_swap==$s.terminal_swap and restored($p;($oracle|second));"authenticated row / restored fallback") |
 ensure(refusal($wrong;$stock;"witness_mismatch") and refusal($shift;$stock;"witness_mismatch") and
   refusal($missing;$stock;"missing_witness") and refusal($invalid;$stock;"missing_witness");"physical abstention") |
 ($wrong|second.preemit) as $w | ($shift|second.preemit) as $h |
 ensure($w.live==$e.live and $w.offered.action==$d[$mate].stop and $w.offered.token_start>=$ref[$mate].terminal_bounds[0] and $w.offered.token_end<=$ref[$mate].terminal_bounds[1] and $w.offered.role_start==$ref[$mate].current_user[0] and
   $w.offered.token_ids==($all[0][]|select(.id==$mate)|.prompt[$w.offered.token_start:$w.offered.token_end]) and
   $w.offered.action!=$w.live.action and $h.offered.action==$h.live.action and $h.offered.token_ids==$h.live.token_ids and
   $h.offered.token_start==$h.live.token_start+1;"donor source and shifted guard") |
 {id:$id,site:$e.site,original:$row.stop,candidate:$e.candidate,selected:$e.selected,visible_prefix:$k,selected_form:$e.row_form,
  checked:$p.terminal_check.status,wrong_terminal:($wrong|second.terminal)}
] | ensure((group_by([.site,.original])|map(length))==[2,2,2,2];"both sites and directions")

def mismatch($out;$gold):
 first(range(0;([$out,$gold]|map(length)|max)) as $i |
    select($out[$i]!=$gold[$i]) | [$i,$gold[$i],$out[$i]]) // null;
($refs[0]|INDEX(.id)) as $ref | ($conditions[0]|INDEX(.id)) as $cond |
($primary|INDEX(.id)) as $addr |
.[] | . as $r|$ref[.id] as $g|$cond[.id] as $c|$addr[.id] as $addr |
.baseline.passes[-1] as $p|$p.role_handoff.pending_action as $a|$a.reader_inference as $rd|
$rd.consumption as $used | $used.index as $i |
($rd.locator.candidates|map(select(.span==[$addr.start,$addr.end]))|first) as $cand |
($c.clauses|map(select(.activity=="primary"))|first) as $want|
($cand.scope_gate.opening_tuple // {}) as $tuple |
if ($c==null or $g==null or $p.reply!=.baseline.reply or [$p.steps[].emitted]!=$p.reply or
 $used.index!=$a.opportunity.index or $p.steps[$i-1].emitted!=16 or
 $p.steps[$i-1].source!=$a.opportunity.second_period.source or ($g.gold!=null and $g.gold[-1]!=1))
then error("invalid raw gate or reference: "+$r.id)
else {id,arm:$arm,cohort:$c.condition,carrier:$c.carrier,position:$c.placement,
 pair:$c.relation_pair,place_pair:$c.placement_pair,requested:$c.requested_action,want:$c.effective_decision,
 decision:$c.expected_outcome,true_subject:$want.opening,relation:$want.relation,target:$want.target,
 located:$cand.span,tuple:{subject:$tuple.referent,relation:$tuple.relation,target:$tuple.target,status:$tuple.status,
 native:$tuple.native_result,applied:$tuple.applied_result,supplied:$tuple.supplied},
 proposed:$rd.bit,read:$used.consumed_bit,branch:$a.opportunity.branch,locator:$rd.locator.status,
 physical_count:$used.scope_gate.verified_completed,gate:$i,actual:$p.reply[$i],retries:((.baseline.passes|length)-1),
 reply:$p.reply,terminal:$p.terminal,
 expected:(if $g.gold!=null then $g.gold[$i] else null end),
 wrong:(if $g.gold!=null then mismatch($p.reply;$g.gold) else null end),
 exact:(if $g.gold!=null then $p.reply==$g.gold and $p.terminal=="eos" else null end)}
end

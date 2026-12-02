def mismatch($actual;$gold):
 first(range(0;([$actual,$gold]|map(length)|max)) as $i|select($actual[$i]!=$gold[$i])|
 [$i,$gold[$i],$actual[$i]]) // null;
($refs[0]|INDEX(.id)) as $refs|($conditions[0]|INDEX(.id)) as $conds|($primary|INDEX(.id)) as $addresses|
.[] | . as $row|$refs[.id] as $g|$conds[.id] as $c|$addresses[.id] as $addr|
.baseline.passes[-1] as $p|$p.role_handoff.pending_action as $a|$a.reader_inference as $rd|
$rd.consumption as $use|$use.index as $i|
(first($rd.locator.candidates[]|select(.span==[$addr.start,$addr.end])) // null) as $cand|
($c.clauses|map(select(.activity=="primary"))|first) as $want|
$cand.scope_gate as $sg|$sg.opening_tuple as $t|
if ($g==null or $c==null or $i==null or $p.reply!=.baseline.reply or [$p.steps[].emitted]!=$p.reply or
 $i!=$a.opportunity.index or $p.steps[$i-1].emitted!=16 or $p.steps[$i-1].source!=$a.opportunity.second_period.source
 or ($g.gold!=null and $g.gold[-1]!=1))
then error("gate, prompt or reference failed at "+$row.id)
else {id,arm:$arm,block:$c.block_id,cohort:$c.condition,carrier:$c.carrier,placement:$c.placement,sign:$c.requested_action,
 target:$want.target,relation:$want.relation,want:$c.effective_decision,outcome:$c.expected_outcome,pair:$c.relation_pair,
 clause:$want.spans.clause.text,address:[$addr.start,$addr.end],admission:$cand.status,structure:$sg.structure,
 command:($sg.command!=null),selected:($rd.locator.selected_span==$cand.span),locator:$rd.locator.status,
 native_truth:$t.native_result,applied:$t.applied_result,
 gate:$i,read:$use.consumed_bit,branch:$a.opportunity.branch,actual:$p.reply[$i],
 expected:(if $g.gold!=null then $g.gold[$i] else null end),
 retried:((.baseline.passes|length)>1),attempts:(.baseline.passes|length),
 initial_exact:(if $g.gold!=null then .baseline.passes[0].reply==$g.gold and .baseline.passes[0].terminal=="eos" else null end),
 terminal:$p.terminal,wrong:(if $g.gold!=null then mismatch($p.reply;$g.gold) else null end),
 exact:(if $g.gold!=null then $p.reply==$g.gold and $p.terminal=="eos" else null end)}
end

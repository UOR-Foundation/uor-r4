def mismatch($actual;$expected):
  first(range(0;([$actual,$expected]|map(length)|max)) as $i |
    select($actual[$i]!=$expected[$i]) | [$i,$expected[$i],$actual[$i]]) // null;
($refs[0]|INDEX(.id)) as $ref | ($conditions[0]|INDEX(.id)) as $cond |
.[] | . as $row | $ref[.id] as $g | $cond[.id] as $c |
.baseline.passes[-1] as $p | $p.role_handoff.pending_action as $a |
$a.reader_inference as $rd | $rd.consumption as $used | $used.index as $i |
if ($c==null or $g==null or $p.reply!=.baseline.reply or [$p.steps[].emitted]!=$p.reply
    or $used.index!=$a.opportunity.index or $p.steps[$i-1].emitted!=16
    or $p.steps[$i-1].source!=$a.opportunity.second_period.source or
    (($c.condition=="conflict")!=($g.gold==null)) or ($g.gold!=null and $g.gold[-1]!=1))
then error("bad physical gate or reference: "+$row.id)
else {arm:$arm,id,condition:$c.condition,location:$c.position,placement_pair:$c.pair_id,
 pred_pair:$c.applicability_pair,applies:$c.applicability,requested:$c.requested_action,
 want:$c.effective_decision,scope:$c.scope_family,wording:$c.wording_set,referent:$c.referent,
 family:$c.family,form:$c.form,qualifier:$c.qualifier_text,body:$c.action_body,
 read:$used.consumed_bit,proposed:$rd.bit,locator:$rd.locator.status,branch:$a.opportunity.branch,
 gate:$i,expected:(if $g.gold==null then null else $g.gold[$i] end),actual:$p.reply[$i],
 retry:((.baseline.passes|length)-1),reply:$p.reply,terminal:$p.terminal,
 wrong:(if $g.gold==null then null else mismatch($p.reply;$g.gold) end),
 exact:(if $g.gold==null then null else $p.reply==$g.gold and $p.terminal=="eos" end)}
end

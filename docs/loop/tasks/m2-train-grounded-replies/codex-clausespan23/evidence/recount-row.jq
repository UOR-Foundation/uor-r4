def first_error($actual;$gold):
  first(range(0;([$actual,$gold]|map(length)|max)) as $i
    | select($actual[$i]!=$gold[$i]) | [$i,$gold[$i],$actual[$i]]) // null;
($refs[0]|INDEX(.id)) as $ref | .[] | . as $row | $ref[.id] as $g |
.baseline.passes[-1] as $p | $p.role_handoff.pending_action as $a |
$a.reader_inference as $read | $read.consumption as $used |
if $g==null or ($p.steps|map(.emitted))!=$p.reply or $row.baseline.reply!=$p.reply
  or $used.index!=$a.opportunity.index or $used.consumed_bit!=$read.bit
  or $p.steps[$used.index-1].emitted!=16 or $p.steps[$used.index-1].source!=$a.opportunity.second_period.source
then error("invalid capture or release "+$row.id) else
  {id,location:$g.location,pair:$g.location_pair,owed:$g.owed,family:$g.repeat_wording,
   scope:$g.scope_wording,job:$g.job_wording,order:$g.order,terminal_action:$g.terminal_action,
   read:$used.consumed_bit,status:$read.status,clause:$read.clause.token_offsets,gate:$used.index,
   expected:$g.gold[$used.index],actual:$p.reply[$used.index],wrong:first_error($p.reply;$g.gold),
   retries:((.baseline.passes|length)-1),exact:($p.reply==$g.gold and $p.terminal=="eos")}
end

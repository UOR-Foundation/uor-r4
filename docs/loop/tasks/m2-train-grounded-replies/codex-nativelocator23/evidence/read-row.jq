def mismatch($actual;$target):
  first(range(0;([$actual,$target]|map(length)|max)) as $i |
    select($actual[$i]!=$target[$i]) | [$i,$target[$i],$actual[$i]]) // null;
def endpoints: if length>0 then [.[0],.[-1]+1] else null end;
($refs[0]|INDEX(.id)) as $ref | ($conditions[0]|INDEX(.id)) as $cond |
($primary|INDEX(.id)) as $prime | ($other|INDEX(.id)) as $alt |
.[] | . as $row | $ref[.id] as $g | $cond[.id] as $c |
(.baseline.passes|last) as $pass | $pass.role_handoff.pending_action as $action |
$action.reader_inference as $reader | $reader.consumption as $use |
$use.index as $gate | ($c.condition=="determinate") as $known |
if $c==null or $g==null or ($known and (($g.gold|type)!="array" or $g.gold[-1]!=1))
  or ((.baseline.passes|map(.reply==[.steps[].emitted])|all)|not)
  or $pass.reply!=.baseline.reply or $reader.bit!=$use.consumed_bit or $gate!=$action.opportunity.index
  or $pass.steps[$gate-1].emitted!=16 or $pass.steps[$gate-1].source!=$action.opportunity.second_period.source
then error("invalid data: "+$arm+" "+$row.id) else
{arm:$arm,id,condition:$c.condition,location:$c.position,pair:$c.pair_id,
 family:$g.repeat_wording,scope:$g.scope_wording,job:$g.job_wording,
 intent:(if $known then $g.owed else null end),read:$use.consumed_bit,
 command:($prime[.id]|[.start,.end]),other:($alt[.id]|[.start,.end]),
 span:($reader.clause.token_offsets|endpoints),locator_status:$reader.locator.status,
 admitted:[$reader.locator.candidates[]?|select(.admission=="admitted")|{span,bit}],
 candidates:($reader.locator.candidates|length),status:$reader.status,
 gate:$gate,actual:$pass.reply[$gate],reply:$pass.reply,terminal:$pass.terminal,
 expected:(if $known then $g.gold[$gate] else null end),
 wrong:(if $known then mismatch($pass.reply;$g.gold) else null end),
 exact:(if $known then $pass.reply==$g.gold and $pass.terminal=="eos" else null end),
 retry:((.baseline.passes|length)-1)}
end

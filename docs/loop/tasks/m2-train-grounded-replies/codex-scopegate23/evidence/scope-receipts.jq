($conditions[0]|INDEX(.id)) as $labels|($primary|INDEX(.id)) as $spans|
[.[]|. as $r|$labels[.id] as $c|$spans[.id] as $s|.baseline.passes[-1].role_handoff.pending_action as $p|
 ($p.reader_inference.locator.candidates|map(select(.span==[$s.start,$s.end]))) as $m|
 if ($m|length)>1 then error("duplicate primary candidate") else . end|
 ($m[0]//{}) as $v|$v.scope_gate as $g|
 {id,condition:$c.condition,wording:$c.wording_set,applicability:$c.applicability,scope_family:$c.scope_family,
  referent:$c.referent,scope_wording:$c.scope,signed:$c.requested_action,effective:$c.effective_decision,
  form:$c.form,action_status:$v.status,admission:$v.admission,seen:($m|length), provisional:$v.bit,
  application:$g.application,classification:$g.native_applicability,predicate:$g.predicate,
  structure:$g.structure,required:$g.required_completed,consumed:$p.reader_inference.consumption.consumed_bit}]|
{rows:length,missing:map(select(.seen!=1)|.id),
 by_scope:group_by([.condition,.wording,.scope_family,.applicability,.predicate,.classification,.application,.structure])|
   map({key:(.[0]|[.condition,.wording,.scope_family,.applicability,.predicate,.classification,.application,.structure]),n:length}),
 unresolved:map(select(.condition=="determinate" and .applicability=="APPLIES" and .consumed==null))
   |group_by([.wording,.scope_family,.action_status,.admission,.application,.structure])|
   map({key:(.[0]|[.wording,.scope_family,.action_status,.admission,.application,.structure]),n:length})}

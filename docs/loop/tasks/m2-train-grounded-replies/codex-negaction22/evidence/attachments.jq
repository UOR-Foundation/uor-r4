def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def address($physical;$authored):
 $physical!=null and $authored!=null and [$physical.token_start,$physical.token_end]==$authored.token_range and
 [$physical.byte_start-1,$physical.byte_end-1]==$authored.byte_range;
def summary:
 {n:length,expected_attached:n(.governs),directed:n(.directed),true_address_bind:n(.governs and .directed and .negator_ok and .action_ok),
  spurious_directed:n(.directed and (.governs and .negator_ok and .action_ok|not)),
  missed_directed:n(.governs and (.directed|not)),anchor_correct:n(.action_ok),wrong_action:n(.has_action and (.action_ok|not)),
  no_unique_action:n(.has_action|not),binding:(map(.binding)|hist),polarity:(map(.polarity)|hist),
  changes_vs_unsigned:n(.physical_vs_unsigned),changes_vs_global:n(.physical_vs_global)};
($labels[0]|INDEX(.id)) as $ann|
map(. as $row|$ann[.id] as $g|.arms.bound[-1].vote.interpretation as $i|
 if $i==null then error("missing treatment telemetry") else . end|
 {wording,intent,ending,group:$g.family,governs:$g.governs_action,has_action:($i.action!=null),
  action_ok:($i.action.kind==$g.action.role and address($i.action.anchor;$g.action)),
  negator_ok:address($i.negator;$g.negator),directed:($i.binding=="directed"),binding:$i.binding,polarity:$i.polarity,
  physical_vs_unsigned:(.arms.bound[-1].vote.winner!=.arms.unsigned[-1].vote.winner),
  physical_vs_global:(.arms.bound[-1].vote.winner!=.arms.global[-1].vote.winner)})|
 {overall:summary,by_group:(group_by(.group)|map({group:first.group}+summary)),
  by_wording:(group_by([.wording,.intent])|map({wording:first.wording,intent:first.intent}+summary))}

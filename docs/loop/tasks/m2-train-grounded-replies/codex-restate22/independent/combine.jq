def require($condition;$reason): if $condition then . else error($reason) end;
def addressed_gate: .opportunity | if .==null then . else del(.branch) end;
def stable_prefix:
  .pending.opportunity.index as $gate |
  {geometry:.state.before_pending,
   form_order:(.state.opening|if $gate!=null and .event.decision.index >= $gate then .event=null else . end),
   first_role:.state.first_role,opener_lookup:.state.full_form_lookup,retry_policy:.state.retry_policy};
def outcome: del(.pending.intervention);
. as [$base,$yes,$no] |
($packet[0].cases|INDEX(.id)) as $cases |
([$base,$yes,$no]|map(INDEX(.id))) as [$b,$y,$n] |
require(all([$b,$y,$n][];keys==($cases|keys));"independent raw case census") |
[
 $cases[] as $case |
 $case.id as $id |
 {native:$b[$id].phases,force_true:$y[$id].phases,force_false:$n[$id].phases} as $arms |
 $arms.native[0].pending.inference as $inference |
 require(all($arms[]; all(.[]; .pending.inference==$inference and .pending.bit==$inference.bit));
   "identical fenced pending inference in every arm and attempt: "+$id) |
 require(all(range(0;([$arms[]|length]|min)); . as $i |
   ([$arms[]|.[$i]|addressed_gate]|unique|length)==1 and
   ([$arms[]|.[$i]|stable_prefix]|unique|length)==1);
   "bit-identical native opening and full raw integer steps through common physical release: "+$id) |
 require(all(range(0;([$arms[]|length]|min)); . as $i |
   $arms.native[$i] as $native |
   ($native.pending.bit) as $bit |
   if $bit==null then true
   elif $bit then ($native|outcome)==($arms.force_true[$i]|outcome)
   else ($native|outcome)==($arms.force_false[$i]|outcome) end);
   "same consumed bit reproduces identical projected state and emitted trajectory: "+$id) |
 (if $case.owed then "force_true" else "force_false" end) as $correct |
 (if $case.owed then "force_false" else "force_true" end) as $swapped |
 $case|{id,order,owed,repeat_wording,wording_group,repeat_pair,stratum,terminal_action,ending,wording}+
 {correct_raw:$correct,swapped_raw:$swapped,arms:($arms+{correct:$arms[$correct],swapped:$arms[$swapped]})}
]

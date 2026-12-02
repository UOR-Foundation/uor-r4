def require($condition;$reason): if $condition then . else error($reason) end;
def addressed_gate: .opportunity | if .==null then . else del(.branch) end;
def earlier($gate): if $gate!=null and .index >= $gate then null else . end;
def stable_prefix:
  .pending.opportunity.index as $gate |
  {steps:.state.before_pending,
   form_order:(.state.opening|if $gate!=null and .event.decision.index >= $gate then .event=null else . end),
   first_role:.state.first_role,opener_lookup:.state.full_form_lookup,retry_policy:.state.retry_policy,
   terminal_input:(.state.instruction_carry|{feature,consume:(.consume|earlier($gate))})};
def outcome: del(.pending.intervention,.pending.reader_inference,.pending.reader_text);
def comparable_arms: ["native","reader","force_true","force_false"];
($packet[0].cases|INDEX(.id)) as $cases |
comparable_arms as $names |
require(length==($names|length); "arm census") |
(map(INDEX(.id))) as $indices |
require(all($indices[];keys==($cases|keys));"independent raw case census") |
[
 $cases[] as $case |
 $case.id as $id |
 require(([$indices[]|.[$id].route]|unique|length)==1;
   "fixed entry and promoted form route before all attempts: "+$id) |
 ([range(0;($names|length)) | {key:$names[.],value:$indices[.][$id].phases}]|from_entries) as $arms |
 $arms.native[0].pending.inference as $inference |
 require(all($arms[]; all(.[]; .pending.inference==$inference and .pending.bit==$inference.bit));
   "identical inherited fenced pending inference in every arm and attempt: "+$id) |
 require(all(range(0;([$arms[]|length]|min)); . as $i |
   ([$arms[]|.[$i]|addressed_gate]|unique|length)==1 and
   ([$arms[]|.[$i]|stable_prefix]|unique|length)==1);
   "same fixed opening, terminal input and full raw step rows through verified physical release: "+$id) |
 require(all(["native","reader"][] | select($arms[.]!=null); . as $arm |
   all(range(0;([$arms[$arm],$arms.force_true,$arms.force_false]|map(length)|min)); . as $i |
     $arms[$arm][$i] as $phase |
     $phase.pending.effective as $bit |
     if $bit==null or $phase.opportunity==null then true
     elif $bit then ($phase|outcome)==($arms.force_true[$i]|outcome)
     else ($phase|outcome)==($arms.force_false[$i]|outcome) end));
   "same consumed bit reproduces identical projected state and emitted trajectory: "+$id) |
 require(all(range(0;([$arms.reader,$arms.native]|map(length)|min)); . as $i |
   $arms.reader[$i] as $reader | $arms.native[$i] as $native |
   if $reader.pending.effective==null and $native.pending.effective==null
   then ($reader|outcome)==($native|outcome) else true end);
   "mutual abstention preserves actual native fallback: "+$id) |
 (if $case.owed then "force_true" else "force_false" end) as $correct |
 (if $case.owed then "force_false" else "force_true" end) as $swapped |
 $case|{id,order,owed,repeat_wording,variant,wording_group,repeat_pair,variant_pair,stratum,terminal_action,ending,wording,
        order_pair,terminal_pair,ordinary_eos,ordinary_exact,
        opening,repeat_clause,terminal_clause,first_user,context,bounds,gold}+
 {correct_raw:$correct,swapped_raw:$swapped,arms:($arms+{correct:$arms[$correct],swapped:$arms[$swapped]})}
]

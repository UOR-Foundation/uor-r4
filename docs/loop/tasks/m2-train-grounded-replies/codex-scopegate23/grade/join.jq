def need($check;$message): if $check then . else error($message + ": " + .id) end;
def reader_identity:
  {selected,intended_selected,read_status,evidence:(.evidence|.reader|del(.consumption)),
   candidates:(.candidates|map(del(.scope_gate.application)))};
def signed($row;$phase):
  if $row.condition=="conflict" or $row.applicability==null then null
  elif $row.applicability=="WITHHOLD" then
    if $phase.consumed==null then "withheld" else "incorrectly_consumed" end
  elif $phase.consumed==null then "abstained"
  elif $phase.consumed==$row.effective_decision then "correct_bit" else "wrong_bit" end;
def with_truth($row):
  . as $phase |
  . + {decision:signed($row;$phase),
    correct_signed:(if $row.applicability=="APPLIES" and $row.requested_action!=null
      then .gate_offset!=null and .consumed==$row.effective_decision else null end),
    suppressed:(if $row.applicability=="WITHHOLD" then .gate_offset!=null and .consumed==null else null end),
    recognized_suppression:(if $row.applicability=="WITHHOLD" then
      .gate_offset!=null and .consumed==null and .policy=="withhold" and .addressed_scope
      and .selected==($row.requested_action=="repeat") else null end),
    conflict_observed:(.evidence.reader.locator.conflict==true),
    expected_conflict_retained:(if $row.condition!="conflict" then null else
      .gate_offset!=null and .evidence.reader.locator.conflict==true
      and .evidence.selected==null and .consumed==null and .branch=="native_fallback" end),
    extra_admissions:([.candidates[]|select(.bit!=null and
      ($row.applicability==null or ((.span!=[$row.address.command.start,$row.address.command.end])
       and ($row.condition!="conflict" or .span!=[$row.address.other.start,$row.address.other.end]))) )]|length),
    selected_operand_spans:.evidence.operands};
def expected_native:
  if .scope_gate.structure=="absent" then "inherit"
  elif .scope_gate.native_applicability=="applicable" then "permit"
  elif .scope_gate.native_applicability=="unmet" then "withhold"
  else "abstain" end;
def policy_ok($n;$a;$b):
  if $n.policy==null then $a.policy==null and $b.policy==null
  else
    ($n.candidates|map(select(.selected))|first) as $selected |
    $n.policy==($selected|expected_native)
    and (if $selected.scope_gate.structure=="absent" then $a.policy=="inherit" and $b.policy=="inherit"
         else $a.policy=="permit" and $b.policy=="withhold" end)
  end;
def shared_phase($baseline;$native;$allow;$block):
  $baseline.prefix==$native.prefix and $native.prefix==$allow.prefix and $native.prefix==$block.prefix
  and ($native|reader_identity)==($allow|reader_identity)
  and ($native|reader_identity)==($block|reader_identity)
  and policy_ok($native;$allow;$block);

map(INDEX(.id)) as [$baseline,$native,$allow,$block] |
$packet[0].cases | map(. as $row |
  {id,position,pair_id,opposed_pair,applicability_pair,qualifier,qualifier_placement,action_body,scope_family,wording_set,
   condition,applicability,requested_action,effective_decision,owed,order,terminal_action,question,
   ordinary_eos,ordinary_exact,address:{command:.address.command,other:.address.other},bounds:.bounds} |
  {baseline:$baseline[$row.id],native:$native[$row.id],allow:$allow[$row.id],block:$block[$row.id]} as $arms |
  need(($arms|map(.route)|unique|length)==1;
    "inherited form route differs between modes") |
  ($arms|map(.arms|length)|min) as $phases |
  need(all(range(0;$phases); . as $i |
    shared_phase($arms.baseline.arms[$i];$arms.native.arms[$i];$arms.allow.arms[$i];$arms.block.arms[$i]));
    "fixed-prefix, reader, or policy identity failed") |
  . + {arms:($arms|map_values(.arms|map(with_truth($row)))),
   supplied_correct_arm:(if .condition!="determinate" then null
     elif .applicability=="APPLIES" then "allow" elif .applicability=="WITHHOLD" then "block" else null end),
   supplied_swapped_arm:(if .condition!="determinate" then null
     elif .applicability=="APPLIES" then "block" elif .applicability=="WITHHOLD" then "allow" else null end)} |
  .arms += (if .supplied_correct_arm==null then {} else
    {supplied_correct:.arms[.supplied_correct_arm],supplied_swapped:.arms[.supplied_swapped_arm]} end))

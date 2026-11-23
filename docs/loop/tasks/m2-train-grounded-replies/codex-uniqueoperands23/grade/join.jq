include "tuple";

def need($ok;$message): if $ok then . else error($message+": "+.id) end;
def trajectory:
  {reply,terminal,retry,discarded,post_gate,first_after_gate,gate_offset,branch,exhausted,
   repeated_period,terminal_receipt,sourced_periods};
def native_reader:
  {selected,action_bit,read_status,intended_selected,
   evidence:(.evidence.reader|del(.consumption)),
   candidates:(.candidates|map(
      (if .scope_gate.scope==null then del(.scope_gate.opening_tuple) else . end) |
      del(.unique,.tuple.addressed,.tuple.applied_result,
       .scope_gate.opening_tuple.unique,.scope_gate.opening_tuple.addressed,.scope_gate.opening_tuple.applied_result,
       .scope_gate.application)))};
def compare($a;$b):
  {signed_change:($a.consumed!=$b.consumed),first_token_change:($a.first_after_gate.emitted!=$b.first_after_gate.emitted),
   first_source_change:($a.first_after_gate.source!=$b.first_after_gate.source),
   branch_change:($a.branch!=$b.branch),retry_change:($a.retry!=$b.retry),
   first_error_changed:($a.wrong!=$b.wrong),same_trajectory:(($a|trajectory)==($b|trajectory)),
   exact_gain:($a.exact_physical==false and $b.exact_physical==true),
   exact_loss:($a.exact_physical==true and $b.exact_physical==false)};
def spans_match($actual;$gold):
  if $gold==null then null else
    ($actual|map({value,byte_range:[.span.byte_start-1,.span.byte_end-1],
       token_range:[.span.token_start,.span.token_end],ids:.span.token_ids})|sort) ==
    ($gold|map({value,byte_range:.span.byte_range,token_range:.span.token_range,ids:.span.ids})|sort)
  end;
def grade($row):
  . as $pass |
  $pass.intended_candidate.unique as $unique |
  ($row.conditions_by_span[($row.address.command.start|tostring)].spans // {}) as $gold |
  (if $unique.status!="bound" or ($pass.intended_selected|not) then null else
   (same_span($unique.selected_referent.span;$gold.referent_supply) and
    same_span($unique.selected_relation.span;$gold.relation) and
    ($unique.selected_referent.value==$row.expected_tuple.referent) and
    ($unique.selected_relation.value==$row.expected_tuple.relation)) end) as $unique_pair |
  . + {
    intended_qualifier:($pass.intended_candidate.scope_read!=null),
    qualifier_physical:($pass.intended_candidate.scope_read.text==$row.qualifier and $row.qualifier!=""),
    intended_owned:($pass.intended_candidate.owned!=null),
    intended_structure:$pass.intended_candidate.scope_gate.structure,
    intended_address_status:($pass.intended_candidate.tuple.addressed.status // "unreported"),
    selection_status:($unique.status // "unreported"),
    selection_matches_design:
      (if $unique==null or $row.adjudication.expected_unique_status==null then null
       else $unique.status==$row.adjudication.expected_unique_status end),
    independently_correct_unique_pair:$unique_pair,
    independently_correct_unique_tuple:
      (if $row.condition=="bound" and $unique.status=="bound" then
        $unique_pair and $pass.tuple.matches.target
      else null end),
    adjudication_reached:
      (if $unique==null then null else $unique.status!="not_reached" end),
    declared_candidates_match:
      (if $unique==null or $unique.status=="not_reached" or $row.adjudication==null then null
       else spans_match($unique.referent_candidates;$row.adjudication.referent_candidates) and
            spans_match($unique.relation_candidates;$row.adjudication.relation_candidates)
       end),
    same_value_distinct_referents:
      (if $unique==null then null else any(($unique.referent_candidates|group_by(.value))[];length>1) end),
    same_value_distinct_relations:
      (if $unique==null then null else any(($unique.relation_candidates|group_by(.value))[];length>1) end),
    conflicting_relations:
      (if $unique==null then null else ($unique.relation_candidates|map(.value)|unique|length)>1 end),
    multiplicity_abstained:
      (if $unique.status!="multiple_candidates" then null
       else $unique.selected_referent==null and $unique.selected_relation==null and
            $pass.consumed==null and $pass.tuple.applied_result==null end),
    signed_binding:($row.condition=="bound" and $pass.intended_selected and $pass.action_bit==$row.signed),
    signed_correct:(if $row.condition=="bound" and $row.truth==true then
      $pass.intended_selected and $pass.consumed==$row.signed else null end),
    false_recognized:(if $row.condition=="bound" and $row.truth==false then
      $pass.intended_selected and $pass.gate_state=="verified_false" and $pass.consumed==null else null end),
    extra_after_null:($pass.gate_offset!=null and $pass.consumed==null and $pass.extra_sourced_job),
    field_source:{
      opening:(if $pass.tuple.addressed.status=="bound" then "supplied"
        elif $unique_pair then "unique"
        elif $unique==null and $pass.intended_selected and $pass.tuple.spans.opening!=null and $pass.tuple.matches.opening then "native" else null end),
      relation:(if $pass.tuple.addressed.status=="bound" then "supplied"
        elif $unique_pair then "unique"
        elif $unique==null and $pass.intended_selected and $pass.tuple.spans.relation!=null and $pass.tuple.matches.relation then "native" else null end),
      target:(if $pass.intended_selected and $pass.tuple.spans.target!=null and $pass.tuple.matches.target then "native" else null end)},
    first_discrepancy:(if $row.condition!="bound" then null
      elif $pass.gate_offset==null then "missing_original_prefix"
      elif $pass.intended_candidate.scope_read==null then "qualifier"
      elif ($pass.intended_selected|not) or $pass.action_bit!=$row.signed then "signed_action"
      elif $unique!=null and $unique.status=="bound" and ($unique_pair|not) then "selected_wrong_address"
      elif $pass.tuple.applied_result==null then "unresolved_operands"
      elif $pass.tuple.applied_result!=$row.truth then "comparison_truth"
      elif $row.truth and $pass.consumed!=$row.signed then "signed_consumption"
      elif $pass.consumed!=null and ($row.truth|not) then "false_condition_consumed"
      elif $pass.exact_physical!=true then "emission"
      else null end)
  };
def compact:
  del(.prefix,.post_gate,.candidates,.evidence.reader,.counterfactual_successors,
      .intended_candidate.scope_gate,.intended_candidate.tuple,.intended_candidate.text);

arm_names as $names |
map(INDEX(.id)) as $raw |
($packet[0].cases|INDEX(.id)) as $cases |
if ($raw|length)!=($names|length) or any($raw[];keys!=($cases|keys)) then error("arm census differs") else . end |
[$packet[0].cases[] as $row |
  ($row|{id,block_id,placement,placement_pair,relation_pair,condition,carrier,expected_tuple,truth,
    expected_outcome,requested_action,signed,owed,order,terminal_action,bounds,ordinary_eos,ordinary_exact,adjudication}) |
  ([range(0;($names|length))|{key:$names[.],value:$raw[.][$row.id]}]|from_entries) as $arms |
  need(($arms|map(.route)|unique|length)==1; "inherited form route changed") |
  ($arms|map(.arms|length)|max) as $phases |
  need(all(range(0;$phases);. as $i |
    [$arms[]|.arms[$i]|select(.!=null)] as $all |
    ($all|map(.prefix)|unique|length)==1
    and ($all|map(native_reader)|unique|length)==1
    and all($all|group_by(.consumed)[];
      map(trajectory|del(.discarded))|unique|length==1));
    "fixed physical prefix, fixed reader, or same-bit generation changed") |
  need(($arms.baseline.arms|length)==($arms.wrong.arms|length)
    and all(range(0;$phases);. as $i |
    $arms.baseline.arms[$i] as $a | $arms.wrong.arms[$i] as $b |
    (($a|trajectory)==($b|trajectory)) and $a.consumed==$b.consumed);
    "wrong-slot supply changed the matching native physical trajectory") |
  ($arms|map_values(.arms|map(grade($row)))) as $grades |
  .+{arms:($grades|map_values(map(compact))),
    paired:({unique:[ "baseline","unique"],correct:["baseline","correct"],
      wrong:["baseline","wrong"],unique_vs_correct:["correct","unique"],correct_vs_wrong:["wrong","correct"]}
      |map_values(. as [$a,$b] | compare($grades[$a][-1];$grades[$b][-1])))}]

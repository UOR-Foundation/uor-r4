include "tuple";

def need($ok;$message): if $ok then . else error($message+": "+.id) end;
def trajectory:
  {reply,terminal,retry,discarded,post_gate,first_after_gate,gate_offset,branch,exhausted,
   repeated_period,terminal_receipt,sourced_periods};
def native_reader:
  {selected,action_bit,read_status,intended_selected,
   evidence:(.evidence.reader|del(.consumption)),
   candidates:(.candidates|map(del(.tuple.addressed,.tuple.applied_result,
       .scope_gate.opening_tuple.addressed,.scope_gate.opening_tuple.applied_result,
       .scope_gate.application,.scope_gate.native_applicability,.scope_gate.required_completed,.scope_gate.predicate)))};
def compare($a;$b):
  {signed_change:($a.consumed!=$b.consumed),first_token_change:($a.first_after_gate.emitted!=$b.first_after_gate.emitted),
   first_source_change:($a.first_after_gate.source!=$b.first_after_gate.source),
   branch_change:($a.branch!=$b.branch),retry_change:($a.retry!=$b.retry),
   first_error_changed:($a.wrong!=$b.wrong),same_trajectory:(($a|trajectory)==($b|trajectory)),
   exact_gain:($a.exact_physical==false and $b.exact_physical==true),
   exact_loss:($a.exact_physical==true and $b.exact_physical==false)};
def grade($row):
  . as $pass |
  . + {
    intended_qualifier:($pass.intended_candidate.scope_read!=null),
    qualifier_physical:($pass.intended_candidate.scope_read.text==$row.qualifier and $row.qualifier!=""),
    intended_owned:($pass.intended_candidate.owned!=null),
    intended_structure:$pass.intended_candidate.scope_gate.structure,
    intended_address_status:($pass.intended_candidate.tuple.addressed.status // "unreported"),
    signed_binding:($row.condition=="bound" and $pass.intended_selected and $pass.action_bit==$row.signed),
    signed_correct:(if $row.condition=="bound" and $row.truth==true then
      $pass.intended_selected and $pass.consumed==$row.signed else null end),
    false_recognized:(if $row.condition=="bound" and $row.truth==false then
      $pass.intended_selected and $pass.gate_state=="verified_false" and $pass.consumed==null else null end),
    extra_after_null:($pass.gate_offset!=null and $pass.consumed==null and $pass.extra_sourced_job),
    field_source:{
      opening:(if $pass.tuple.addressed.status=="bound" then "supplied"
        elif $pass.intended_selected and $pass.tuple.spans.opening!=null and $pass.tuple.matches.opening then "native" else null end),
      relation:(if $pass.tuple.addressed.status=="bound" then "supplied"
        elif $pass.intended_selected and $pass.tuple.spans.relation!=null and $pass.tuple.matches.relation then "native" else null end),
      target:(if $pass.intended_selected and $pass.tuple.spans.target!=null and $pass.tuple.matches.target then "native" else null end)},
    first_discrepancy:(if $row.condition!="bound" then null
      elif $pass.gate_offset==null then "missing_original_prefix"
      elif $pass.intended_candidate.scope_read==null then "qualifier"
      elif ($pass.intended_selected|not) or $pass.action_bit!=$row.signed then "signed_action"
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
    expected_outcome,requested_action,signed,owed,order,terminal_action,bounds,ordinary_eos,ordinary_exact}) |
  ([range(0;($names|length))|{key:$names[.],value:$raw[.][$row.id]}]|from_entries) as $arms |
  need(($arms|map(.route)|unique|length)==1; "inherited form route changed") |
  ($arms|map(.arms|length)|max) as $phases |
  need(all(range(0;$phases);. as $i |
    [$arms[]|.arms[$i]|select(.!=null)] as $all |
    ($all|map(.prefix)|unique|length)==1
    and all($all|group_by(.consumed)[];
      map(trajectory|del(.discarded))|unique|length==1));
    "fixed physical prefix or same-bit generation changed") |
  need(all(range(0;$phases);. as $i |
    all([["baseline","supply"],["baseline","wrong"],["owner","both"],["owner","owner_wrong"]][]; . as [$a,$b] |
      if $arms[$a].arms[$i]==null or $arms[$b].arms[$i]==null then true
      else ($arms[$a].arms[$i]|native_reader)==($arms[$b].arms[$i]|native_reader) end));
    "supplies changed native reader or candidate acceptance") |
  need(all(range(0;$phases);. as $i |
    all([["baseline","wrong"],["owner","owner_wrong"]][]; . as [$a,$b] |
      $arms[$a].arms[$i]==null or $arms[$b].arms[$i]==null or
      (($arms[$a].arms[$i]|trajectory)==($arms[$b].arms[$i]|trajectory)
        and $arms[$a].arms[$i].consumed==$arms[$b].arms[$i].consumed)));
    "wrong-slot supply changed the matching native physical trajectory") |
  ($arms|map_values(.arms|map(grade($row)))) as $grades |
  .+{arms:($grades|map_values(map(compact))),
    paired:({owner:["baseline","owner"],supply:["baseline","supply"],both:["baseline","both"],
      add_owner:["supply","both"],add_supply:["owner","both"],wrong:["baseline","wrong"],
      owner_wrong:["owner","owner_wrong"],correct_vs_wrong:["wrong","supply"],both_vs_wrong:["owner_wrong","both"]}
      |map_values(. as [$a,$b] | compare($grades[$a][-1];$grades[$b][-1])))}]

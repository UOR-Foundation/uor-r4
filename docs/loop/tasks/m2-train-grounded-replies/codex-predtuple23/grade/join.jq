include "tuple";

def need($check;$message): if $check then . else error($message+": "+.id) end;
def trajectory:
  {reply,terminal,retry,discarded,post_gate,first_after_gate,gate_offset,branch,exhausted,
   repeated_period,terminal_receipt,sourced_periods};
def old_reader:
  {selected,action_bit,read_status,intended_selected,
   evidence:(.evidence.reader|del(.consumption)),
   candidates:(.candidates|map(del(.tuple,.scope_gate.opening_tuple,.scope_gate.application,
                                   .scope_gate.native_applicability,.scope_gate.required_completed,
                                   .scope_gate.predicate)))};
def extracted:
  .candidates|map([{span,selected},(.tuple|del(.applied_result,.supplied))]);
def selected_tuple_correct:
  .intended_selected and .tuple.status=="bound" and
    .tuple.matches=={opening:true,relation:true,target:true};
def accepted_tuple_correct:
  any(.candidates[]; .intended and .tuple.status=="bound" and
    .tuple.matches=={opening:true,relation:true,target:true});
def with_truth($row):
  . as $pass |
  . + {
    accepted_tuple_correct:accepted_tuple_correct,selected_tuple_correct:selected_tuple_correct,
    same_scope_truth:(if $row.condition!="bound" then null else
      .tuple.applied_result==$row.truth and selected_tuple_correct end),
    correct_signed:(if $row.condition!="bound" or $row.truth==false then null else
      .gate_offset!=null and .consumed==$row.signed end),
    correctly_withheld:(if $row.condition!="bound" or $row.truth==true then null else
      .gate_state=="verified_false" and .consumed==null end),
    extra_after_null:(.gate_offset!=null and .consumed==null and .extra_sourced_job),
    fallback_source:(if .branch=="native_fallback" then
      {first:.first_after_gate,extra_sourced_job:.extra_sourced_job,job_periods:[.sourced_periods[2:][]|select(.job)]}
      else null end),
    predicate_errors:[.candidates[]|select(.intended and .tuple!=null)|
      {status:.tuple.status,values:.tuple.native,evidence:.tuple.spans,matches:.tuple.matches}],
    branch_source_backed:(.gate_offset!=null and
      (if .consumed==true then any(.sourced_periods[2:][]; .job)
       elif .consumed==false then (.extra_sourced_job|not) else null end))
  };
def compare($a;$b):
  {same_output:($a.reply==$b.reply and $a.terminal==$b.terminal),
   same_trajectory:(($a|trajectory)==($b|trajectory)),operative_flip:($a.consumed!=$b.consumed),
   first_token_flip:($a.first_after_gate.emitted!=$b.first_after_gate.emitted),
   first_source_flip:($a.first_after_gate.source!=$b.first_after_gate.source),
   branch_flip:($a.branch!=$b.branch),first_wrong_a:$a.wrong,first_wrong_b:$b.wrong,
   a_consumed:$a.consumed,b_consumed:$b.consumed,a_exact:$a.exact_physical,b_exact:$b.exact_physical,
   a_first:$a.first_after_gate,b_first:$b.first_after_gate,a_eos:($a.terminal=="eos"),b_eos:($b.terminal=="eos")};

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
    [$arms|del(.baseline)[]|.arms[$i]|select(.!=null)] as $new |
    ($all|map(.prefix)|unique|length)==1
    and ($all|map(old_reader)|unique|length)==1
    and ($new|map(extracted)|unique|length)==1
    and all($all|group_by(.consumed)[];map(trajectory)|unique|length==1));
    "fixed prefix, signed reader, extracted tuple, or same-bit physical replay changed") |
  need(all(range(0;$phases);. as $i |
    all(["eq2","eq3"][];. as $eq | ("ge"+$eq[2:]) as $ge |
      $arms[$eq].arms[$i]==null or $arms[$ge].arms[$i]==null or
      ((($arms[$eq].arms[$i]|trajectory)==($arms[$ge].arms[$i]|trajectory))
        and $arms[$eq].arms[$i].consumed==$arms[$ge].arms[$i].consumed)));
    "equality and threshold disagreed at fixed target two or three") |
  need(if ($arms.baseline.arms[-1].action_bit==null and
    ($row.condition=="unbound" or $row.condition=="conflict")) then
    all($arms|del(.baseline)[]|.arms[];
      .tuple.applied_result==null and .consumed==null)
    else true end;
    "supplied tuple bound an unbound action or selected a conflict") |
  ($arms|map_values(.arms|map(with_truth($row)))) as $grades |
  ($row.expected_tuple // {}) as $tuple |
  (if $tuple.referent=="opening" and $tuple.relation!=null and $tuple.target!=null then
    tuple_arm($tuple.relation;$tuple.target) as $correct |
    (if $tuple.relation=="exactly" then "at_least" else "exactly" end) as $swap_rel |
    tuple_arm($swap_rel;$tuple.target) as $swap |
    {correct:$correct,swapped:$swap,paired:compare($grades[$correct][-1];$grades[$swap][-1])}
   else null end) as $joined |
  .+{arms:($grades|map_values(map(del(.prefix,.post_gate)))),
    supplied:$joined,native_vs_baseline:compare($grades.baseline[-1];$grades.native[-1]),
    native_vs_supplied:(if $joined==null then null else compare($grades.native[-1];$grades[$joined.correct][-1]) end),
    equal_vs_threshold:[range(1;4) as $n |
      ($n|tostring) as $x | {target:$n}+compare($grades["eq"+$x][-1];$grades["ge"+$x][-1])]}]

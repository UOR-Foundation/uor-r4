include "tuple";
include "release";

def same_reader:
  {selected,consumption,candidates,ownership,intended_selected,structure,policy,read_status,
   gate_state,bit:.action_bit,tuple,unique,evidence};
def same_prefix:
  {prefix,first_two,opener_ok,gate_offset};
def actual_prefix($baseline;$candidate):
  ($baseline|same_prefix)==($candidate|same_prefix) and
  ($baseline|same_reader)==($candidate|same_reader);
def slot_class($row;$phase):
  if $phase.gate_offset==null then "unreached"
  elif geometry($row;$phase).crossing then "crossing"
  elif $phase.branch_ok and ($phase.first_after_gate.source==null or
    (geometry($row;$phase) | .raw_crossing and .adjacent_fact!=null)) then "passing"
  else "other" end;
def path:
  {reply,terminal,first_wrong:.wrong,first_wrong_copy_address,wrong_after_prefix,
   first_after_gate,first_two,gate_state,gate_expected,gate_offset,consumed,read_status,branch,
   first_physical_exact:.exact_physical,exact,exhausted,retry,discarded,post_gate,slots,
   repeated_period,terminal_receipt,sourced_periods,extra_sourced_job,direct_retry_evidence};
def outcome($baseline;$candidate):
  {exact_gain:($baseline.exact_physical==false and $candidate.exact_physical==true),
   exact_loss:($baseline.exact_physical==true and $candidate.exact_physical==false),
   first_wrong_before:$baseline.wrong,first_wrong_after:$candidate.wrong,
   release_token_before:$baseline.first_after_gate.emitted,
   release_token_after:$candidate.first_after_gate.emitted,
   release_source_before:$baseline.first_after_gate.source,
   release_source_after:$candidate.first_after_gate.source,
   release_corrected:($baseline.branch_ok==false and $candidate.branch_ok==true),
   release_regressed:($baseline.branch_ok==true and $candidate.branch_ok==false),
   changed: (($baseline|path)!=( $candidate|path))};
def judge_pair($row;$arm;$baseline;$candidate):
  ($candidate|path) + {
    release:release_grade($row;$arm;$baseline;$candidate),
    authenticated:($candidate.gate_offset!=null),
    matched_baseline_phase:($baseline!=null),
    retained_prefix:(if $baseline==null then null else actual_prefix($baseline;$candidate) end),
    matched_phase_outcome:(if $baseline==null then null else outcome($baseline;$candidate) end)
  };
def intact_foils($all):
  all(range(0;([$all.both,$all.wrong]|map(length)|min)); . as $i |
    $all.both[$i] as $a | $all.wrong[$i] as $b |
    if $b.release.foil_rejected then
      ($a.release.applied_destination or $a.release.receipt.destination.status=="stock_kept"
        or $a.release.receipt.destination.status=="lookup_miss") and $a.release.veto==$b.release.veto and
      $a.release.receipt.stock==$b.release.receipt.stock and
      $a.release.receipt.destination.expected_source==$b.release.receipt.destination.expected_source and
      $a.release.receipt.destination.proposed_token==$b.release.receipt.destination.proposed_token and
      $a.release.receipt.destination.proposed_source!=$b.release.receipt.destination.proposed_source
    else true end);
def physical_case($row;$all):
  if $row.condition!="bound" then true
  else
    all($all[];all(.[]; .gate_offset==null or
      (.intended_selected and .action_bit==$row.signed and
        .tuple.applied_result==$row.truth and .consumed==$row.effective and
        (if $row.truth then .gate_state=="verified_true" else .gate_state=="verified_false" end))))
  end;

arm_names as $names |
map(INDEX(.id)) as $scored |
($packet[0].cases|INDEX(.id)) as $cases |
require(($names|length)==($scored|length) and all($scored[];keys==($cases|keys));"Arm census differs") |
[$packet[0].cases[] as $row |
  ($row|{id,block_id,condition,order,placement,carrier,truth,signed,terminal_action,bounds,
    preserved_successor:(.preserved_successor==true),eligible:([.eligible[2:4][]|{start,end,section_start,text}]),
    determinate:(.gold!=null),ordinary_exact,ordinary_eos}) |
  ([range($names|length)|{key:$names[.],value:$scored[.][$row.id]}]|from_entries) as $all |
  require(($all|map(.route)|unique|length)==1;"Inherited route changed "+.id) |
  ($all|map_values(.arms)) as $phases |
  require(physical_case($row;$phases);"Fixed operand truth, signed bit, or consumption changed "+.id) |
  (slot_class($row;$phases.baseline[0])) as $initial |
  (slot_class($row;$phases.baseline[-1])) as $returned |
  ($phases|to_entries|map(.key as $arm |
    .value as $passes |
    .value=[range($passes|length) as $i|judge_pair($row;$arm;$phases.baseline[$i];$passes[$i])])|from_entries) as $graded |
  require(all($graded[];all(.[];.retained_prefix!=false));"Common pre-gate path or selector changed "+.id) |
  require(all($graded[];all(.[];
    if (.authenticated|not) or .release.decision=="unresolved" or .release.receipt.protected_fact==true then
      .matched_phase_outcome.changed!=true
    else true end));"Unresolved, protected or unreleased control changed native trajectory "+.id) |
  require(intact_foils($graded);"Same-token rejected foil lacks its authentic applied control "+.id) |
  .+{baseline_initial:$initial,baseline_returned:$returned,arms:$graded,
     compare:($phases|map_values({initial:outcome($phases.baseline[0];.[0]),
       returned:outcome($phases.baseline[-1];.[-1]),
       introduced_retry:(($phases.baseline|length)==1 and length==2),
       avoided_retry:(($phases.baseline|length)==2 and length==1)}))}] |
{
  rows:length,
  controls:{
    crossed:[.[]|select(any(.arms.baseline[];.release.crossing))|.id],
    protected_fact:[.[]|select(any(.arms.both[];.release.receipt.protected_fact==true))|.id],
    preserved_passing:[.[]|select(.baseline_returned=="passing" and
      ((.compare.both.returned.release_regressed|not)) and
      (.arms.baseline[-1].first_after_gate==.arms.both[-1].first_after_gate))|.id],
    accepted_repeat:[.[]|select(any(.arms.both[];.release.decision=="repeat" and .release.applied_destination))|.id],
    refused_same_token:[.[]|select(.arms as $a|any(range($a.wrong|length); . as $i |
      $a.wrong[$i].release.foil_rejected and $a.both[$i].release.applied_destination))|.id],
    stop:[.[]|select(.terminal_action=="stop" and any(.arms.both[];
      (.release.decision=="verified_false" or .release.decision=="signed_omit") and
      (.release.applied_destination or .release.receipt.destination.status=="stock_kept")))|.id],
    home:[.[]|select(.terminal_action=="home" and any(.arms.both[];
      (.release.decision=="verified_false" or .release.decision=="signed_omit") and
      (.release.applied_destination or .release.receipt.destination.status=="stock_kept")))|.id],
    unresolved:[.[]|select(any(.arms.both[];.release.decision=="unresolved" and
      .release.receipt!=null and .release.receipt.destination==null))|.id],
    unreached:[.[]|select(any(.arms.both[];.authenticated|not))|.id]
  },
  cases:.
}

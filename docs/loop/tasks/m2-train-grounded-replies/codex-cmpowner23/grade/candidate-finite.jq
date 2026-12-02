include "tuple";

def need($ok;$reason): if $ok then . else error($reason) end;
def bytes($p;$a;$b): [$p[$a:$b][]|$pieces[0][.]]|add // [];
def decode($p;$a;$b): bytes($p;$a;$b)|implode;
def trim: gsub("^ +| +$";"");
def physical_text($p;$lo;$hi;$span;$address):
  ($span.token_start) as $a | ($span.token_end) as $b |
  ((bytes($p;$lo;$a)|length)+$span.byte_first_in_token) as $x |
  ((bytes($p;$lo;$b-1)|length)+$span.byte_end_in_last_token) as $y |
  need($lo<=$a and $a<$b and $b<=$hi and [$a,$b]==$address and
    [$span.byte_start,$span.byte_end]==[$x,$y] and $span.token_ids==$p[$a:$b] and $x<$y;
    "finite span has a changed token or byte address") |
  (decode($p;$lo;$hi)[$x:$y]);
def address($span): [$span.start,$span.end];
def first_period($p;$s): first(range($s;($p|length))|select($p[.]==16));
def expected($case;$arm;$count):
  (ownership_arm($arm) and $case.internal_no and ($case.genuine_negation|not)) as $owned |
  (($case.genuine_negation|not) and (($case.internal_no|not) or $owned)) as $qualified |
  ($qualified and supply_arm($arm) and (wrong_arm($arm)|not)) as $addressed |
  (if $qualified and ($addressed or $case.wording=="familiar") then
    tuple_test({referent:"opening",relation:$case.comparison,target:$case.target};$count)
    else null end) as $truth |
  {owned:$owned,qualified:$qualified,addressed:$addressed,truth:$truth,
   native_truth:(if $qualified and $case.wording=="familiar" then $truth else null end),
   bit:(if $qualified then $case.signed else null end),
   consumed:(if $truth==true then $case.signed else null end)};
def grade($case;$arm;$raw;$row;$right;$wrong):
  $raw.prompt as $p | $raw.baseline.passes[-1] as $pass |
  $pass.role_handoff.pending_action as $pending |
  $pending.reader_inference as $reader |
  $reader.consumption as $consume |
  $pending.opportunity as $gate |
  $reader.clause.current_user_start as $lo |
  $reader.clause.current_user_end as $hi |
  decode($p;$lo;$hi) as $user |
  $row.job_entry_start as $job | $row.home_entry_start as $home |
  first_period($p;$job) as $jp | first_period($p;$home) as $hp |
  $gate.first_period.index as $j | $gate.second_period.index as $h |
  $gate.index as $at |
  need($p==$row.prompt and $gate.order=="job_first" and $gate.first_period.source==$jp
    and $gate.second_period.source==$hp and $at==$h+1 and $p[$lo-4:$lo]==[201,55,2728,28]
    and ($user|contains($case.text))
    and ($pass.steps[3:$j+1]|map(.source))==[range($job;$jp+1)]
    and ($pass.steps[$j+4:$h+1]|map(.source))==[range($home;$hp+1)]
    and [$pass.steps[$j].emitted,$pass.steps[$h].emitted]==[16,16] and $pass.steps[$at].index==$at
    and $pass.reply==($pass.steps|map(.emitted)) and ($pass.terminal=="eos")==($pass.reply[-1]==1)
    and $consume.scope_gate.verified_completed==2 and $consume.scope_gate.mode==mode_name($arm)
    and $consume.index==$at;
    "candidate finite trajectory lacks original physical gate, prefixes or terminal: "+$case.id+" / "+$arm) |
  need(all([$right,$wrong][]; . as $inputs |
    (decode($p;$inputs.referent.start;$inputs.referent.end)|trim)==$case.referent and
    (decode($p;$inputs.relation.start;$inputs.relation.end)|trim)==$case.relation)
    and $wrong.referent.end<$right.referent.start and $wrong.relation.end<$right.relation.start;
    "finite wrong inputs lack verbatim alternate physical addresses") |
  (first($reader.locator.candidates[]|select(.span[0]<=$right.referent.start and .span[1]>=$right.referent.end))) as $candidate |
  $candidate.scope_gate as $scope | $scope.opening_tuple as $tuple |
  $scope.comparison_negator_owner as $owner | $tuple.addressed as $addressed |
  expected($case;$arm;2) as $expect |
  need(($scope.scope!=null)==$expect.qualified and ($owner!=null)==$expect.owned
    and $reader.bit==$expect.bit and $consume.consumed_bit==$expect.consumed
    and $tuple.applied_result==$expect.truth and $tuple.native_result==$expect.native_truth
    and $gate.branch==(if $expect.consumed==true then "native_job"
      elif $expect.consumed==false then "terminal" else "native_fallback" end)
    and (if $expect.qualified then $scope.structure==$case.shape else $scope.structure=="ambiguous" end);
    "candidate finite scope, typed truth, or signed consumption disagreed: "+$case.id+" / "+$arm) |
  need(($expect.qualified|not) or ($tuple.target==$case.target and
    ($tuple.target_span as $span |
     physical_text($p;$lo;$hi;$span;[$span.token_start,$span.token_end]))==(["one","two","three"][$case.target-1])
    and $tuple.target_span.byte_start>=$scope.scope.byte_start and $tuple.target_span.byte_end<=$scope.scope.byte_end);
    "candidate finite native target is missing or outside the qualifier") |
  need($owner==null or (physical_text($p;$lo;$hi;$owner;address($right.relation))==$case.relation
    and ($case.relation|startswith("no ")) and $owner.byte_start>=$scope.scope.byte_start
    and $owner.byte_end<=$scope.scope.byte_end); "candidate finite ownership is outside the original lower-bound phrase") |
  (if wrong_arm($arm) then $wrong else $right end) as $sidecar |
  need(if $expect.qualified and supply_arm($arm) then
    [$addressed.referent_address,$addressed.relation_address]==[address($sidecar.referent),address($sidecar.relation)]
    and (if $expect.addressed then
      $addressed.status=="bound" and $addressed.referent=="opening" and $addressed.relation==$case.comparison
      and physical_text($p;$lo;$hi;$addressed.referent_span;address($right.referent))==$case.referent
      and physical_text($p;$lo;$hi;$addressed.relation_span;address($right.relation))==$case.relation
    else $addressed.status=="invalid_span" and $addressed.referent_span==null and $addressed.relation_span==null end)
    else $addressed==null end; "candidate finite supplied receipt disagreed with original or wrong slot") |
  {mode:$arm,truth:$tuple.applied_result,owner:($owner!=null),qualified:($scope.scope!=null),
   signed:$reader.bit,consumed:$consume.consumed_bit,supply:$addressed.status,
   successor:($pass.steps[$at]|{emitted,source}),terminal:$pass.terminal,prefix:$pass.steps[:$at],reply:$pass.reply};

arm_names as $names |
map(INDEX(.id)) as $streams |
($cases[0]|if type=="array" then . else .cases end|INDEX(.id)) as $spec |
($strict[0].rows|INDEX(.id)) as $rows |
($correct|INDEX(.id)) as $right |
($wrong|INDEX(.id)) as $wrong |
need(($streams|length)==($names|length) and
  all(($streams+[$rows,$right,$wrong])[];keys==($spec|keys)); "candidate finite arm case census") |
[$spec[] as $case |
  [range(0;($names|length)) as $i |
    grade($case;$names[$i];$streams[$i][$case.id];$rows[$case.id];$right[$case.id];$wrong[$case.id])]
    as $grades |
  need(($grades|map(.prefix)|unique|length)==1 and
    all($grades|group_by(.consumed)[];map({reply,terminal,successor})|unique|length==1);
    "candidate finite pre-gate or same-bit writer path changed") |
  $case+{arms:($grades|map(del(.prefix)))}]

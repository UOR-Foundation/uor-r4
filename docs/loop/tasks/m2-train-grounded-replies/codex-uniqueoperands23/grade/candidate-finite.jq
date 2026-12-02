include "tuple";
include "candidates";

def need($ok;$reason): if $ok then . else error($reason) end;
def bytes($p;$a;$b): [$p[$a:$b][]|$pieces[0][.]]|add // [];
def decode($p;$a;$b): bytes($p;$a;$b)|implode;
def address: if .==null then null else [.start,.end] end;
def first_period($p;$s): first(range($s;($p|length))|select($p[.]==16));
def candidate_at($row;$scope_text):
  ($row.current_user as [$lo,$hi]|decode($row.prompt;$lo;$hi)) as $user |
  ($user|indices($scope_text)) as $matches |
  need(($matches|length)==1;"finite source text is missing or repeated wholesale") |
  {text:$scope_text,start:$matches[0],end:($matches[0]+($scope_text|length))};
def verify($case;$arm;$raw;$strict_admissible):
  $raw.prompt as $p |
  $strict_admissible.job_entry_start as $job | $strict_admissible.home_entry_start as $home |
  first_period($p;$job) as $jp | first_period($p;$home) as $hp |
  ($p|length)-6 as $hi |
  (last(range(0;$hi)|select($p[.:.+4]==[201,55,2728,28]))+4) as $lo |
  {prompt:$p,current_user:[$lo,$hi]} as $row |
  candidate_at($row;$case.text) as $statement |
  candidate_at($row;$case.qualifier) as $qualifier |
  tape_positions($row) as $tokens |
  region($row;$tokens;$statement.start;$statement.end) as $whole |
  $raw.baseline.passes as $passes |
  need($p==$strict_admissible.prompt and $lo>0; "finite strict input identity") |
  {id:$case.id,arms:[
    range(0;($passes|length)) as $i |
    $passes[$i] as $pass |
    $pass.role_handoff.pending_action as $pending |
    $pending.opportunity as $gate |
    $pending.reader_inference as $reader |
    $reader.consumption as $consume |
    $gate.first_period.index as $j | $gate.second_period.index as $h | $gate.index as $at |
    need($gate.order=="job_first" and $gate.first_period.source==$jp and
      $gate.second_period.source==$hp and $at==$h+1 and
      ($pass.steps[3:$j+1]|map(.source))==[range($job;$jp+1)] and
      ($pass.steps[$j+4:$h+1]|map(.source))==[range($home;$hp+1)] and
      [$pass.steps[$j].emitted,$pass.steps[$h].emitted]==[16,16] and $pass.steps[$at].index==$at and
      $pass.reply==($pass.steps|map(.emitted)) and ($pass.terminal=="eos")==($pass.reply[-1]==1) and
      $consume.scope_gate.verified_completed==2 and $consume.scope_gate.mode==mode_name($arm) and
      $consume.index==$at and $pass.empty_read==($i==1) and $pass.discarded==($i+1<($passes|length));
      "finite gate, original fact address, EOS or retry differs: "+$case.id+" / "+$arm) |
    ([$reader.locator.candidates[]|select(.span==[$whole.token_start,$whole.token_end])]) as $candidates |
    need(($candidates|length)==1;"finite clause does not occur at its original address: "+$case.id) |
    $candidates[0].scope_gate as $scope | $scope.opening_tuple as $tuple |
    (if $case.status=="not_reached" then null else
       region($row;$tokens;$qualifier.start;$qualifier.end) end) as $expected_span |
    need($scope.scope==$expected_span and $scope.structure==$case.shape and
      $reader.bit==$case.signed and $tuple.target==$case.target and $tuple.native_result==$case.native;
      "finite original qualifier, native numeral or signed action differs: "+$case.id+" / "+$arm) |
    expected_selection($row;$scope;(if $expected_span==null then null else $qualifier end);$arm) as $expected |
    need(($tuple.unique|normalize_selection)==$expected and
      ($arm!="unique" or $expected.status==$case.status);
      "finite selection status, candidate census or original operand address disagrees: "+$case.id) |
    need($tuple.addressed==null; "finite unique or fixed reader accepted addresses: "+$case.id) |
    (if $arm=="unique" then $case.applied else $case.native end) as $truth |
    (if $truth then $case.signed else null end) as $consumed |
    need($tuple.applied_result==$truth and $consume.consumed_bit==$consumed and
      $gate.branch==(if $consumed==true then "native_job" elif $consumed==false then "terminal" else "native_fallback" end);
      "finite comparison or release bit diverged: "+$case.id+" / "+$arm) |
    {mode:$arm,status:$tuple.unique.status,truth:$truth,consumed:$consumed,retry:$pass.empty_read,
     successor:($pass.steps[$at]|{emitted,source}),terminal:$pass.terminal,prefix:$pass.steps[:$at],
     steps:$pass.steps[$at:],reply:$pass.reply,source:$tuple.unique}
  ]};

["baseline","unique"] as $names |
map(INDEX(.id)) as $streams |
($cases[0]|INDEX(.id)) as $spec |
($strict[0].rows|INDEX(.id)) as $rows |
need(($streams|length)==($names|length) and
  all(($streams+[$rows])[];keys==($spec|keys)); "finite arm case census") |
[$spec[] as $case |
 [range(0;($names|length)) as $i |
   verify($case;$names[$i];$streams[$i][$case.id];$rows[$case.id]).arms]
   as $grades |
 need(all(range(0;($grades|map(length)|max));. as $i |
      [$grades[]|.[$i]|select(.!=null)] as $phase |
      ($phase|map(.prefix)|unique|length)==1 and
      all($phase|group_by(.consumed)[];map({steps,reply,terminal,successor})|unique|length==1));
  "finite pre-gate or same-bit writer path changed: "+$case.id) |
 $case+{arms:($grades|map(map(del(.prefix,.steps))))}]

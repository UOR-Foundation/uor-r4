include "common";

def without_termination: .fourth.eos_release==null and .fourth.span.release_index==null;
def validate_addresses($case):
  $case.prompt as $prompt | $case.reply as $reply | $case.steps as $steps |
  require(($reply|length)==($steps|length) and
    all(range(0;$reply|length); . as $i | $steps[$i] as $s |
      ($s.raw|length)==23 and ($s.proposal_raw|length)==23 and $s.raw[22]==$reply[$i] and
      ($s.raw[21]==4294967295 or ($prompt+$reply[:$i])[$s.raw[21]]==$s.raw[22]));
    "invalid fixture step \($case.fixture)");
def check_factorial($case):
  $case.fourth as $f | ($f.policy!="eos") as $physical |
  $f.span as $span | $f.eos_release as $eos | $f.gate.authenticated_start as $source |
  require($f.gate.control_row_won and $f.gate.restore_index==15 and $f.gate.opener_matched==3 and
    $case.reply[15:20]==[617,2097,315,911,16] and $case.prompt[$source:$source+2]==[911,16] and
    ($case.second.events[0] | .matched and .source_matches and .actual_source==$source) and
    $span.period_index==19 and $span.period_source==$source+1 and
    $span.events[0].copy_action==(if $physical then "native_entry" else "observed" end) and
    $span.events[1].copy_action==(if $physical then "native_next" else "observed" end) and
    $span.events[0].actual_source==(if $physical then $source else null end) and
    $span.events[1].actual_source==(if $physical then $source+1 else null end) and
    (if $physical then $case.steps[18].raw[16:21]==[3,0,0,0,0] and
      $case.steps[19].raw[16:21]==[3,0,0,0,0] and $case.steps[19].raw[14]==$source
     else $case.steps[18:20]==($case.steps[18:20]|map(.raw=.proposal_raw)) end) and
    (if $f.policy=="entry" then $eos==null and $case.reply[20]==888
     else $eos.index==20 and $eos.status=="installed" and $eos.overlay_won and
       $eos.lookup.state=="nothing" and $eos.lookup.outcome=="form" and
       $eos.lookup.winner.entry==[1,0,0,0,1] and $case.reply[20]==1 end);
    "invalid finite control \($f.policy)");
def one($records;$fixture):
  [$records[]|select(.fixture==$fixture)] |
  if length==1 then .[0] else error("expected one \($fixture) fixture") end;

. as $records |
[$records[]|select(.fixture=="factorial")] as $positive |
[$records[]|select(.fixture=="occupied_eos")] as $collision |
[$records[]|select(.fixture=="retry")] as $retry |
require(($records|length)==18 and ($positive|map(.fourth.policy)|sort)==["both","entry","eos"] and
  ($collision|map(.fourth.policy)|sort)==["both","eos"] and ($retry|length)==2;
  "fixture coverage differs") |
reduce ($records[]|select(.steps!=null)) as $case (.; validate_addresses($case)) |
reduce $positive[] as $case (.; check_factorial($case)) |
require(all($collision[]; .fourth.eos_release as $e |
  $e.status=="collision" and ($e.overlay_won|not) and $e.lookup.outcome=="ladder" and
  $e.actual_token==888 and $e.actual_source==null and
  any($e.lookup.rows[].entries[]; .token==2222 and .status=="rejected_non_eos"));
  "colliding EOS fixture did not preserve ordinary row and fallback") |
require(($retry|map(.discarded))==[true,false] and
  ($retry|map(.fourth.eos_release.empty))==[false,true] and
  ($retry|map(.fourth.eos_release.overlay_won))==[false,true] and
  ($retry|map(.reply[20]))==[888,1] and
  all($retry[]; .fourth.gate.restore_index==15 and .fourth.eos_release.index==20);
  "retry fixture did not honor existing empty-pass transitions") |
require((one($records;"nothing") | .reply[-1]==1 and .fourth.span==null and
  .fourth.gate.control_row_won==false and without_termination) and
  (one($records;"occupied_third") | .reply[15]==617 and .fourth.span==null and
  .fourth.gate.control_row_won==false and without_termination) and
  (one($records;"period_cap") | .terminal=="cap" and .reply[-1]==16 and
  .fourth.span.release_pending_at_end and without_termination) and
  (one($records;"opener_cap") | .terminal=="cap" and .fourth.gate.opener_matched==2 and
  .fourth.span.events==[] and without_termination) and
  (one($records;"wrong_opener") | .reply[16]!=2097 and .fourth.gate.status=="opener_mismatch" and
  .fourth.span.events==[] and without_termination);
  "negative gate, wrong opener or cap fixture differs") |
require((one($records;"mismatched_span") | .reply[18]==900 and
  .fourth.span.stop=="mismatch" and (.fourth.span.events|length)==1 and without_termination) and
  (one($records;"incidental_period") | .reply[19]==16 and
  .fourth.span.stop=="mismatch" and .fourth.span.period_index==null and without_termination);
  "mismatched span or incidental period fixture differs") |
require(all("native_eos_at_entry","native_eos_inside_span"; one($records;.) |
  .terminal=="eos" and .reply[-1]==1 and .steps[-1].proposal_raw[22]==1 and
  .fourth.span.stop=="native_eos" and without_termination);
  "early native EOS did not take precedence") |
require((one($records;"stale_second_source") | .reply[15]==617 and
  .fourth.gate.control_row_won and .fourth.gate.status=="second_source_unverified" and
  .fourth.gate.authenticated_start==null and .fourth.span==null and without_termination) and
  (one($records;"occupied_stored_eos") | (.reply[20]==1) and (.fourth.eos_release |
    .status=="collision" and (.overlay_won|not) and .lookup.winner.entry==[1,0,0,0,1]));
  "stale source or stored winning EOS fixture differs") |
{records:($records|length), fixtures:($records|map(.fixture)|unique),
 causal_cells:($positive|map({policy:.fourth.policy,
   source:.fourth.span.events[-1].actual_source, eos:.fourth.eos_release.overlay_won,
   after_period:.reply[20]})),
 collider_fallback:($collision|length), retry:($retry|map(.reply[20]))}

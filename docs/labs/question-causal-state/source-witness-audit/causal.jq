include "common";
include "events";

def policies: ["off","verified","absent","wrong-address"];
def old_pass: .miss_events |= map(del(.certificate));
def old_run: .baseline.passes |= map(old_pass);
def trajectory: del(.discarded,.unresolved_missed,.miss_events);
def target($pass):
  $pass.job_carry.anchor_index as $h |
  [.miss_events[] | select($h!=null and .index==$h+3 and .form==1223 and .tier=="own"
      and .rank==0 and .entry==[2,7,4,0,268] and .dependency.kind=="pointer_stand"
      and .dependency.stand_by=="pair"
      and .dependency.failure=="no_bound_stand" and .resolution=="unresolved")];

def assert_anchor($carry;$pass;$h):
  require($h!=null and $carry.policy=="both" and $carry.form==1223 and $carry.form_only and
    $carry.local_history_enabled and $carry.anchor_source==null and $carry.anchor_token==2997 and
    $pass.steps[$h].emitted==2997 and $pass.steps[$h].source==null and $pass.steps[$h].form==1223 and
    $pass.reply[$h:$h+3]==[2997,1541,435]; "expected selected post-home opener and native job phrase");

def native_certificate($d;$pass;$miss):
  $d.prompt as $prompt | ($prompt|length) as $start |
  $d.job_entry_start as $source | $prompt[$source] as $token |
  $miss.index as $i | $pass.job_carry as $carry | $carry.anchor_index as $h |
  $pass.steps[3] as $first | $pass.steps[$i] as $step |
  $miss.decision.witness as $w |
  ($prompt+$pass.reply[:$i]) as $context |
  ($carry.decisions[]|select(.index==$i)|.lookup) as $lookup |
  assert_anchor($carry;$pass;$h) |
  require(($source|is_u32) and $source<$miss.decision.current_turn_floor and
    $first.action=="entry_latch" and $first.active_before==null and
    $first.source==$source and $first.attempt_source==$source and $first.emitted==$token and
    $first.active_after==$source and $pass.reply[:3]==[2997,1541,435] and
    $first.index==3 and $first.index<$h and ($prompt[$source-1]==435);
    "original first job entry was unseen before repeat on \($d.id)") |
  require($miss.decision.expected_copy==null and $step.active_before==null and
    $step.attempt_source==null and $step.action=="released" and
    $step.kind==0 and $step.entry!=$miss.entry and $step.form==1223 and
    $w.origin=="selected_row" and $w.right>=$w.minimum_right and $w.right>=2 and
    $w.source==$source and $w.token==$token and $w.entry==$step.entry and $w.form==$step.form and
    $w.form_index==$miss.form_index and $w.history==$miss.history and $w.tail==$miss.tail and
    $w.empty==$miss.empty and $step.proposal_raw==$step.raw and
    $step.stock_source==$source and $step.source==$source and $step.stock_token==$token and
    $step.emitted==$token and $step.proposal_raw[21:23]==[$source,$token] and
    $step.raw[21:23]==[$source,$token] and $w.entry[0]==2 and $w.entry[2]>0;
    "selected native read and emission did not attest the original first job entry on \($d.id)") |
  verify_dependency($context;$miss;$start) |
  require(native_source($context;$start;$step.lookup_cursor;$miss.dependency.floor;
              $miss.dependency.stand_by;$w.entry)==$source and
    $lookup.winner.source==$source and $lookup.winner.token==$token and $lookup.winner.entry==$w.entry and
    $lookup.winner.history==$w.history and $lookup.winner.tail==$w.tail and
    any($lookup.rows[] | select(.tier==$miss.tier and .form==$miss.form and .history==$miss.history)
      | .entries[]; .entry==$miss.entry and .status=="unreadable" and .source==null and .slot==$miss.slot) and
    any($lookup.rows[] | select(.form==$w.form and .history==$w.history)
      | .entries[]; .entry==$w.entry and .status=="qualified" and .source==$source and .token==$token
        and .slot==$w.slot and .right==$w.right and .wrong==$w.wrong);
    "recorded operator did not replay a failed native read and its distinct winning read on \($d.id)") |
  {index:$i,anchor:$h,source:$source,token:$token,prior_entry:$first.index,selected:$w,
   prompt_aliases:([$prompt|indices($token)[]|select(.!=$source)]),
   consulted_same_token_aliases:([$lookup.rows[].entries[]|select(.status=="qualified" and
     .token==$token and .source!=null and .source!=$source)|{entry,source,token}])};

def envelope($d;$arm;$who):
  ($arm.passes|length) as $n | $arm.passes[-1] as $retain |
  require(($n==1 or $n==2) and $arm.empty_read_retry==($n==2) and
    ($arm.passes[0].empty_read|not) and $arm.passes[0].discarded==($n==2) and
    $arm.passes[0].unresolved_missed==($n==2) and $retain.empty_read==($n==2) and
    ($retain.discarded|not) and $retain.steps==$arm.steps and $retain.reply==$arm.reply;
    "pass disposition does not replay \($who)") |
  reduce range(0;$n) as $i (.;
    $arm.passes[$i] as $p |
    require($p.unresolved_missed==any($p.miss_events[];.resolution=="unresolved") and
      $p.missed==(($p.miss_events|length)>0) and $p.terminal==expected_terminal($p.reply);
      "retry flag or terminal drifted \($who)/\($i)") |
    validate_steps($d.prompt;$p;"\($who)/\($i)"));

def certify($d;$test;$policy;$native):
  $test.certificate as $c |
  require($c!=null and $c.policy==$policy and $c.anchor_index==$native.anchor and
    $c.original_job_source==$native.source and $c.expected_source==$native.source;
    "certificate omitted independent source anchor \($d.id)/\($policy)") |
  require(
    if $policy=="verified" then $c.presented_source==$native.source and $c.presented_token==$native.token
      and $c.outcome=="accepted"
    elif $policy=="absent" then $c.presented_source==null and $c.presented_token==null
      and $c.outcome=="absent_witness"
    elif $policy=="wrong-address" then
      if ($native.prompt_aliases|length)==0 then
        $c.presented_source==null and $c.presented_token==null and $c.outcome=="no_alternate_address"
      else
        any($native.prompt_aliases[];.==$c.presented_source) and $c.presented_token==$native.token
          and $c.alternate_prompt_source==$c.presented_source and $c.outcome=="wrong_source_address"
      end
    else true end;
    "invalid experimental control \($d.id)/\($policy)");

def compare_first($d;$arm;$off;$policy;$native):
  $arm.passes[0] as $q | $off.passes[0] as $p |
  require(($q|trajectory)==($p|trajectory) and
    ($q.miss_events|length)==($p.miss_events|length) and
    (($arm.passes[1]|if .==null then null else old_pass end)==($off.passes[1]|if .==null then null else old_pass end)
      or ($policy=="verified" and $arm.passes[1]==null and $native!=null));
    "native writer or retained retry changed without authorization \($d.id)/\($policy)") |
  reduce range(0;$p.miss_events|length) as $j (.;
    $p.miss_events[$j] as $prior | $q.miss_events[$j] as $test |
    require(($test|del(.certificate,.resolution))==($prior|del(.certificate,.resolution));
      "native miss evidence changed \($d.id)/\($policy)/\($j)") |
    if $native!=null and $prior.index==$native.index and $prior.form==1223 and $prior.tier=="own" and
       $prior.entry==[2,7,4,0,268] then
      certify($d;$test;$policy;$native) |
      require(if $policy=="verified" then $test.resolution=="selected_job_source"
              else $test.resolution==$prior.resolution end;
              "wrong H+3 disposition \($d.id)/\($policy)")
    else
      require($test.resolution==$prior.resolution and $test.certificate==null;
        "non-target miss changed \($d.id)/\($policy)/\($j)")
    end);

def observed_misses($p):
  [$p.miss_events[] | select(.resolution=="unresolved") |
    {index,offset:(if $p.job_carry==null then null else .index-$p.job_carry.anchor_index end),
     form,tier,entry,failure:.dependency.failure,actual:.decision.raw[22],actual_source:(.decision.raw[21]|word_option),
     selected:.decision.witness}];
def summary($a):
  {certificate:([$a.passes[0].miss_events[]|.certificate|select(.!=null)][0]),
   passes:[$a.passes[]|{reply,terminal,discarded,empty_read,anchor:.job_carry.anchor_index,
     restored:.job_carry.restore_lookup,remaining:observed_misses(.)}]};

only_document("dispatch";$dispatch) as $d |
only_document("predictions";$predictions) as $p |
only_document("prior both";$prior) as $old |
($d.rows|map(.id)|sort) as $ids |
require($ids==($ids|unique) and ($p|keys)==(policies|sort) and
  all($p[]; (map(.id)|sort)==$ids) and ($old|map(.id)|sort)==$ids;
  "prediction rows do not contain exactly the dispatched cases") |
($p|map_values(INDEX(.[];.id))) as $by | INDEX($old[];.id) as $old |
[$d.rows[] as $row |
  $by.off[$row.id].baseline as $off | ($off.passes[0]|target(.)) as $targets |
  require(($targets|length)<=1 and ($by.off[$row.id]|old_run)==$old[$row.id];
    "off policy drifted from the frozen combined baseline \($row.id)") |
  (if ($targets|length)==0 then null
   else native_certificate($row;$off.passes[0];$targets[0]) end) as $native |
  reduce policies[] as $policy (.;
    $by[$policy][$row.id] as $q |
    require(($q|keys)==["baseline","id","prompt"] and
      $q.prompt==$row.prompt and $q.baseline.form_route==$off.form_route;
      "writer inputs or upstream form choice changed \($row.id)/\($policy)") |
    envelope($row;$q.baseline;"\($row.id)/\($policy)") |
    if $policy=="off" then . else compare_first($row;$q.baseline;$off;$policy;$native) end) |
  {id:$row.id,native:$native,arms:(reduce policies[] as $policy ({};
       .[$policy]=summary($by[$policy][$row.id].baseline)))}] as $rows |
{reached:($rows|length),targets:([$rows[]|select(.native!=null)]|length),
 same_token_prompt_aliases:([$rows[]|select((.native.prompt_aliases|length)>0)]|length),
 actual_consulted_same_token_aliases:([$rows[]|select((.native.consulted_same_token_aliases|length)>0)]|length),
 rows:$rows}

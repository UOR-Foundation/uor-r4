include "gate";
def need($ok;$why): if $ok then . else error($why) end;
def outstanding: [.miss_events|to_entries[]|select(.value.resolution=="unresolved")|.key];
def policy:
 . as $b | ($b.passes|length)>0 and $b.empty_read_retry==$b.passes[0].unresolved_missed and
 ($b.passes|map(.empty_read))==(if $b.empty_read_retry then [false,true] else [false] end) and
 all($b.passes[]; . as $p | .retry_policy=="selective" and .discarded==((.empty_read|not) and .unresolved_missed) and
   .unresolved_missed==(($p|outstanding|length)>0) and
   .direct_retry_evidence.retry_event_ordinals==($p|outstanding)) and
 all($b.passes[1:][]; .assistant_successor==null and .job_evidence==null and .job_open==null);
def authentic($w):
 . as $p | .job_open as $j | $j.status=="latched" and $j.source_verified==true and
 [$j.index,$j.form,$j.declaration_start,$j.job_entry_start,$j.expected_source,$j.expected_token,$j.offered_source,$j.offered_token]==
 [2,1223,($w.opener.job_at-5),$w.job[0],$w.opener.is_at,435,$w.opener.is_at,435] and
 [.steps[2].action,.steps[2].source,.steps[2].emitted,.steps[3].incoming_cursor]==
 ["job_open_successor",$w.opener.is_at,435,$w.opener.is_at] and
 $p.steps[2].proposal_raw[21:23]==[($j.native_source//4294967295),$j.native_token];
def copied($w):
 . as $p | [range($w.job[0];$w.job[1]+1) as $s |
   $p.steps[3+$s-$w.job[0]] |
   .source==$s and .emitted==$w.prompt[$s] and .incoming_cursor==$s-1 and .lookup_cursor==$s-1 and
   .attempt_source==$s and .action==(if $s==$w.job[0] then "entry_latch" else "continue" end) and
   .release_armed==($s==$w.job[1])] | all;
def first_address($w;$p;$active;$endpoint):
 ($w.gold|index(16))+1 as $i |
 (reduce ([[$i,$w.assistant_live-1],[$i+1,$w.assistant_live]]
   +(if $active then [[2,$w.opener.is_at]] else [] end)
   +(if $endpoint then [[$i+2,$w.assistant_live+1]] else [] end))[] as [$j,$a]
   ($w.copy_sources;.[$j]=$a)) as $sources |
 first(range(0;($sources|length)) as $j|select($sources[$j]!=null and $p.steps[$j].source!=$sources[$j])|
   {index:$j,expected_source:$sources[$j],actual_source:$p.steps[$j].source,expected_token:$w.gold[$j],actual_token:$p.reply[$j]})//null;
def classify($w;$s):
 if $s==null then "no_address"
 elif $s==$w.home.value_start then "home_start"
 elif $s>=$w.home.value_start and $s<=$w.home.value_end then "home_other"
 elif $s==$w.foil.value_start then "foil_start"
 elif $s>=$w.foil.value_start and $s<=$w.foil.value_end then "foil_other"
 elif $s>=$w.assistant[0] and $s<=$w.assistant[1] then "assistant"
 elif $s>=($w.prompt|length) then "generated"
 else "other_prompt" end;
def step($w;$s): if $s==null then null else $s|{index,action,incoming_cursor,lookup_cursor,source,emitted,
  classification:classify($w;.source),native_source:.proposal_raw[21],native_token:.proposal_raw[22]} end;
def home($w;$p;$i):
 ($w.home.value_end-$w.home.value_start+1) as $len |
 [range(0;$len) as $j | $p.steps[$i+$j] as $s | $w.home.value_start+$j as $a |
  {index:($i+$j),expected_source:$a,expected_token:$w.prompt[$a],actual:step($w;$s)}] as $run |
 {next:step($w;$p.steps[$i]),through_period:$run,
  entire_home:all($run[]; .actual.source==.expected_source and .actual.emitted==.expected_token),
  contiguous_cursors:all($run[1:][];.actual.incoming_cursor==.expected_source-1 and .actual.lookup_cursor==.expected_source-1),
  prefix_through_period:($p.reply[:$i+$len]==$w.gold[:$i+$len])};
def eligible($w;$p):
 [.miss_events|to_entries[]|select(.value|.resolution=="unresolved" and
   .index==2 and (.form|IN(9,33,1223)) and .tier=="own" and .slot==0 and .rank==0 and
   .tail==33 and .wrong==0 and .history==$p.steps[2].raw[6:14] and
   .dependency.start==($w.prompt|length) and .dependency.anchor==(($w.prompt|length)-1) and
   .dependency.anchor_token==$w.prompt[-1] and .dependency.preceding_token==$w.prompt[-2] and
   .dependency.reach==2 and .dependency.before==1085 and .dependency.wide==false and
   .decision.witness.origin=="selected_row" and .decision.witness.form==1223 and
   .decision.witness.source==$p.steps[2].stock_source and .decision.witness.token==$p.steps[2].stock_token and .entry==[2,0,2,0,1085] and .empty==false and
   .dependency.kind=="pointer_stand" and .dependency.failure=="no_bound_stand" and
   .decision.action=="job_open_successor" and .decision.attempt_source==$w.opener.is_at and
   .decision.raw==$p.steps[2].raw and .decision.proposal_raw==$p.steps[2].proposal_raw)|.key];
def without_policy:
 del(.period_evidence,.job_evidence,.unresolved_missed,.discarded,.direct_retry_evidence.retry_event_ordinals) |
 .miss_events|=map(del(.resolution));
def endpoint($w;$p;$i;$wrong):
 $w.assistant_live as $live|$p.assistant_span as $a|$p.assistant_successor as $s|$p.steps[$i+2] as $tail|
 [$s.turn_start,$s.turn_end,$s.index,$s.opener_index,$s.expected_source,$s.offered_source,$s.expected_token,$s.offered_token,$s.status]==
 [$w.assistant[0],$w.assistant[1],$i+1,$i,$live,$live,2097,2097,"latched"] and
 [$p.steps[$i].source,$p.steps[$i+1].source,$p.steps[$i+1].emitted,$p.steps[$i+1].incoming_cursor,$p.steps[$i+1].lookup_cursor,$p.steps[$i+1].action]==
 [$live-1,$live,2097,$live-1,$live-1,"assistant_next"] and
 [$a.index,$a.live_index,$a.live_source,$a.endpoint_source,$a.turn_start,$a.turn_end,$a.expected_token,$a.offered_token,$a.span_verified,
  $a.incoming_cursor,$a.lookup_cursor,$tail.incoming_cursor,$tail.lookup_cursor]==
 [$i+2,$i+1,$live,$live+1,$w.assistant[0],$w.assistant[1],315,315,true,$live,$live,$live,$live] and
 $tail.proposal_raw[21:23]==[$a.native_source,$a.native_token] and
 (if $wrong then [$a.status,$a.released,$a.offered_source,$tail.source,$tail.emitted]==["wrong_address",false,$w.home.value_start-1,$a.native_source,$a.native_token]
 else [$a.status,$a.released,$a.offered_source,$tail.source,$tail.emitted,$tail.action]==["latched",true,$live+1,$live+1,315,"assistant_span_endpoint"] end);
def job_evidence($w;$p;$old;$matched;$ord):
 $p.job_evidence as $j |
 (if $matched then
 [$j.copy_verified,$j.index,$j.offered_index,$j.job_entry_start,$j.period_source,$j.expected_source,$j.expected_token,$j.offered_source,$j.offered_token,$j.status]==
 [true,2,2,$w.job[0],$w.job[1],$w.opener.is_at,435,$w.opener.is_at,435,"accepted"] and
 $j.resolved_ordinals==$ord and $j.outstanding_ordinals==($p|outstanding) and
 [$j.events[]|[.ordinal,.form,.outcome]]==[$ord[] as $o|[$o,$old.miss_events[$o].form,"accepted"]]
 else $j==null end) and
 all(range(0;($old.miss_events|length));. as $o|$p.miss_events[$o].resolution==
  (if $matched and ($ord|index($o))!=null then "job_opener_alternative" else $old.miss_events[$o].resolution end));
def event_location: [.index,.form,.tier,.slot,.rank,.entry];
def unresolved($p;$clean;$k):
 [($clean.miss_events//[])[]|select(.resolution=="unresolved")|event_location] as $before |
 [$p.miss_events|to_entries[]|select(.value.resolution=="unresolved")|. as $e|.value |
  {ordinal:$e.key,index,form,tier,slot,rank,entry,history,resolution,failure:.dependency.failure,
   at_or_after_fault:(.index>=$k),strictly_after_fault:(.index>$k),
   already_unresolved_same_location:((event_location) as $key|$before|index($key)!=null)}];
def score_row($w;$n;$policy_peer;$r;$sc):
 $w.id as $id | $n.baseline.passes[0] as $clean | $policy_peer.baseline.passes[0] as $ungated | $r.baseline.passes[0] as $p |
 ($w.gold|index(16))+1 as $i|$i+3 as $v|$w.home.value_end-$w.home.value_start+1 as $len|$v+$len as $k|
 ($arm|startswith("wrong-")) as $wrong|($arm|endswith("gated")) as $gated|
 ($clean|authentic($w)) as $job | ($clean|copied($w)) as $jobcopy |
 ($clean|eligible($w;$clean)) as $early | ($ungated|eligible($w;$ungated)) as $ord |
 home($w;$clean;$v) as $h|
 ($job and $jobcopy and $clean.assistant_span.status=="latched" and ($early|length)>0 and $h.entire_home and $h.contiguous_cursors and
  $clean.steps[$k]!=null and $clean.steps[$k].emitted!=$w.prompt[$w.job[0]] and $clean.steps[$k].source!=$w.job[0]) as $target |
 $p.suffix_read as $s|$clean.steps[$k] as $original|$p.steps[$k] as $effect|
 need($r.prompt==$n.prompt and $r.home_locator==$n.home_locator and ($r.baseline|policy) and $early==$ord and
  ($p|without_policy)==($ungated|without_policy) and
  ($r.baseline.passes[1]==null or $r.baseline.passes[1]==$n.baseline.passes[1]) and
  all($r.baseline.passes[1:][];.suffix_read==null and .period_evidence==null);
  "changed generation across policies, retry predicate or fallback "+$id) |
 need(if $target then endpoint($w;$p;$i;false) and $clean.reply[:$k]==$w.gold[:$k] and $p.steps[:$k]==$clean.steps[:$k] and
  $p.reply[:$k]==$w.gold[:$k] and $p.steps[$v].incoming_cursor==$w.assistant_live+1 and $p.steps[$v].lookup_cursor==$w.assistant_live+1 and
  $p.steps[$k-1].source==$w.home.value_end and $p.steps[$k-1].emitted==16 and $effect.incoming_cursor==$w.home.value_end and
  $effect.lookup_cursor==$original.lookup_cursor and $effect.proposal_raw==$original.proposal_raw
  else $r==$n end;"changed prefix, original home period or negative-scope row "+$id) |
 need(if $wrong and $target then
   $s!=null and [$s.status,$s.index,$s.period_index,$s.period_source,$s.home_source,$s.incoming_cursor,$s.lookup_cursor,
     $s.native_source,$s.native_token,$s.selected_source,$s.selected_token,$s.offered_source,$s.offered_token]==
    ["applied",$k,$k-1,$w.home.value_end,$w.home.value_start,$w.home.value_end,$original.lookup_cursor,
     (if $original.proposal_raw[21]==4294967295 then null else $original.proposal_raw[21] end),$original.proposal_raw[22],
     $original.source,$original.emitted,$w.job[0],$w.prompt[$w.job[0]]] and
   [$effect.action,$effect.source,$effect.emitted,$effect.raw[0],$effect.raw[16:21],$effect.attempt_source]==
   ["post_home_wrong_source",$w.job[0],$w.prompt[$w.job[0]],4,[3,0,0,0,0],$w.job[0]] and
   (if $p.steps[$k+1]!=null then $p.steps[$k+1].incoming_cursor==$w.job[0]
    else $p.exhaustion!=null and [$p.exhaustion.index,$p.exhaustion.incoming_cursor,$p.exhaustion.lookup_cursor]==[$k+1,$w.job[0],$w.job[0]] end) and
   [$p.steps[]|select(.action=="post_home_wrong_source")|.index]==[$k]
  else $s==null and ([$p.steps[]|select(.action=="post_home_wrong_source")]|length)==0 end;
  "fault receipt, clean decision, live emission or propagated cursor disagreement "+$id) |
 need((if $gated and $target then gate_witness($w;$p;$i;$v;$len;$ord;true;"gated") else $p.period_evidence==null end) and
  job_evidence($w;$p;$ungated;($gated and $target);$ord);
  "period gate or retained event disposition disagreement "+$id) |
 ($sc.attempts|to_entries|map(.key as $j|.value|$r.baseline.passes[$j] as $pass|
   first_address($w;$pass;$j==0 and $job;$j==0 and $target) as $err|
   .+{exhaustion:$pass.exhaustion,first_address:$err,original_exact:(.literal_exact and $err==null),
    first_either:([.literal_first_wrong,$err]|map(select(.!=null))|min_by(.index))})) as $attempts|
 unresolved($p;$clean;$k) as $events|
 {id:$id,fact:$w.fact,wording:$w.wording,question:$w.question,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,pair:$w.pair,
  expected:$sc.expected_reply,attempts:$attempts,retry:$sc.retry,target:$target,eligible_events:$ord,job_opener_authenticated:$job,
  previous_outstanding:($clean|outstanding),outstanding:($p|outstanding),job_evidence:$p.job_evidence,period_evidence:$p.period_evidence,
  after_boundary:step($w;$p.steps[$k+1]),fault:$s,fault_index:$k,clean_next:step($w;$original),clean_next_kind:(if $original.emitted==1 then "eos" else "continuation" end),
  gold_next_token:$w.gold[$k],first_source_divergence:(if $wrong and $target then
    {index:$k,clean_source:$original.source,actual_source:$effect.source,clean_token:$original.emitted,actual_token:$effect.emitted} else null end),
  first_steps:($p.steps|length),second_steps:($r.baseline.passes[1].steps|length),total_steps:([$r.baseline.passes[].steps|length]|add),
  unresolved:$events,late:[$events[]|select(.at_or_after_fault)],first_new_late:([$events[]|select(.at_or_after_fault and (.already_unresolved_same_location|not))]|first)};
($native[0]|INDEX(.id)) as $n|($peer[0]|INDEX(.id)) as $q|($raw[0]|INDEX(.id)) as $r|($scores[0]|INDEX(.id)) as $s|
[.[] as $w|score_row($w;$n[$w.id];$q[$w.id];$r[$w.id];$s[$w.id])]

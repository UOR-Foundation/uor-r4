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
def correct_stop($pass;$limit):
 ($pass.steps|length) as $count | $count<=$limit and
 if $pass.terminal=="eos" then $pass.reply[-1]==1 and $pass.exhaustion==null
 elif $pass.terminal=="cap" then $count==$limit and $pass.exhaustion==null and all($pass.reply[];.!=1)
 elif $pass.terminal=="exhausted" then $count<$limit and $pass.exhaustion.index==$count and
   $pass.exhaustion.incoming_cursor==$pass.steps[-1].source and all($pass.reply[];.!=1)
 else false end;
def reason($miss;$ex):if $miss and $ex then "both" elif $miss then "unresolved" elif $ex then "exhaustion" else "none" end;
def err_kind($pass;$w;$err):
 if $err==null then null
 elif $err.actual_token==null and $err.index>=($pass.reply|length) and $err.index<($w.gold|length) then "missing"
 elif $err.expected_token==null then "extra" else "emitted_wrong" end;
def guard($w;$p;$clean;$i;$k):
 $p.suffix_read as $s|$p.steps[$k] as $read|$clean.steps[$k] as $norm|
 $s.status=="applied" and $s.index==$k and $s.period_index==$k-1 and
 [$s.home_source,$s.period_source,$s.incoming_cursor,$s.selected_token,$s.selected_source,$s.offered_source,$s.offered_token]==
 [$w.home.value_start,$w.home.value_end,$w.home.value_end,$norm.emitted,$norm.source,$w.job[0],$w.prompt[$w.job[0]]] and
 $p.steps[:$k]==$clean.steps[:$k] and $p.reply[:$k]==$w.gold[:$k] and $norm.proposal_raw==$read.proposal_raw and
 [$read.source,$read.emitted,$read.action,$read.raw[0],$read.raw[16:21]]==[$w.job[0],$w.prompt[$w.job[0]],"post_home_wrong_source",4,[3,0,0,0,0]] and
 (if $p.exhaustion.index==$k+1 then $p.exhaustion.incoming_cursor==$w.job[0] and $p.exhaustion.lookup_cursor==$w.job[0]
 else $p.steps[$k+1].incoming_cursor==$w.job[0] end);
def check($w;$n;$baseline;$oracle;$row;$score):
 $w.id as $id|$row.baseline as $b|$b.passes[0] as $p|$baseline.baseline.passes[0] as $prior|
 $n.baseline.passes[0] as $clean|($arm|startswith("cap-")) as $cap|($arm|startswith("wrong-")) as $wrong|
 ($arm|endswith("-extra")) as $extra| (if $cap then 21 else 48 end) as $limit|
 ($p|outstanding) as $left|(($left|length)>0) as $miss|($p.terminal=="exhausted") as $ex|
 ($miss or ($extra and $ex)) as $retry|reason($miss;($extra and $ex)) as $reason|
 ($w.gold|index(16))+1 as $i|$i+3 as $v|$v+$w.home.value_end-$w.home.value_start+1 as $k|
 ($clean|authentic($w)) as $job|($job and ($clean|copied($w)) and $clean.assistant_span.status=="latched" and
  (home($w;$clean;$v)|.entire_home and .contiguous_cursors)) as $target|
 need($row.home_locator==$n.home_locator and $row.prompt==$n.prompt and
   ($p|del(.exhaustion_retry,.discarded))==($prior|del(.exhaustion_retry,.discarded)) and
   $p.unresolved_missed==$miss and $left==$p.direct_retry_evidence.retry_event_ordinals and
   $b.empty_read_retry==$retry and $p.discarded==$retry and
   ($b.passes|map(.empty_read))==(if $retry then [false,true] else [false] end) and
   all($b.passes[];correct_stop(.;$limit)) and all($b.passes[1:][];.exhaustion_retry==null and .discarded==false and .suffix_read==null);
   "pass trace, ledger, selection or terminal mismatch "+$id) |
 need(if $extra then $p.exhaustion_retry=={decode_end:$p.terminal,limit:$limit,exhaustion_index:$p.exhaustion.index,
     unresolved_miss:$miss,exhausted_before_eos:$ex,retry:$retry,reason:$reason}
   else $p.exhaustion_retry==null and $row==$baseline end;"exhaustion reason or reference arm mismatch "+$id) |
 need(if $cap then $p.steps==$clean.steps[:$limit] and $p.reply==$clean.reply[:$limit] and $p.suffix_read==null
   elif $wrong and $target then guard($w;$p;$clean;$i;$k)
   else $p.suffix_read==null and $p.steps==$clean.steps end;"wrong cap prefix, source challenge or scope "+$id) |
 need(if $target and ($p.steps|length)>=$k then
    endpoint($w;$p;$i;false) and ($p|authentic($w)) and ($p|copied($w)) and
    (home($w;$p;$v)|.entire_home and .contiguous_cursors) and $p.reply[:$k]==$w.gold[:$k] and
    $p.period_evidence.status=="accepted" and $p.period_evidence.period_index==$k-1 and
    $p.period_evidence.period_source==$w.home.value_end and $p.period_evidence.verified_through_index==$k-1 and
    $p.period_evidence.outstanding_ordinals==$left and $p.period_evidence.resolved_ordinals==$p.job_evidence.resolved_ordinals
   else true end;"verified home period or evidence lost "+$id) |
 ($oracle.baseline.passes[1]) as $ref_fallback|
 need(if $retry then (if $prior!=null and $baseline.baseline.passes[1]!=null then $b.passes[1]==$baseline.baseline.passes[1] else true end) and
   (if $ref_fallback!=null then
      if $cap and ($ref_fallback.steps|length)>$limit then $b.passes[1].steps==$ref_fallback.steps[:$limit]
      else $b.passes[1]==$ref_fallback end
    else $baseline.baseline.passes[1]!=null end)
   else true end;"fallback identity disagrees with independent oracle "+$id) |
 ($score.attempts|to_entries|map(.key as $j|.value|$b.passes[$j] as $a|
   first_address($w;$a;$j==0 and $job;$j==0 and $target) as $err |
   .+{first_address:$err,first_either:([.literal_first_wrong,$err]|map(select(.!=null))|min_by(.index)),
    original_exact:(.literal_exact and $err==null),error_kind:err_kind($a;$w;.literal_first_wrong),
    first_missing:(if ($a.reply|length)<($w.gold|length) then {index:($a.reply|length),token:$w.gold[$a.reply|length]} else null end),
    exhaustion:$a.exhaustion})) as $attempts |
 {id:$id,fact:$w.fact,wording:$w.wording,question:$w.question,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,pair:$w.pair,
  expected:$score.expected_reply,attempts:$attempts,retry:$retry,target:$target,job_opener_authenticated:$job,limit:$limit,
  reason:$reason,miss:$miss,exhaustion:$ex,outstanding:$left,period_resolved:($p.period_evidence.resolved_ordinals//[]),suffix_read:$p.suffix_read,
  cutoff_gold_length:($w.gold|length),cutoff_expected:$w.gold[21],post_home_clean_token:$clean.reply[$k],
  real_cap:($p.terminal=="cap"),eos_at_cap:($p.terminal=="eos" and ($p.reply|length)==$limit),
  independent_fallback:($retry and $ref_fallback!=null),first_steps:($p.steps|length),second_steps:($b.passes[1].steps|length),
  total_steps:([$b.passes[].steps|length]|add)};
($native[0]|INDEX(.id)) as $n|($peer[0]|INDEX(.id)) as $base|($oracle[0]|INDEX(.id)) as $o|
($raw[0]|INDEX(.id)) as $r|($scores[0]|INDEX(.id)) as $s|[.[] as $w|check($w;$n[$w.id];$base[$w.id];$o[$w.id];$r[$w.id];$s[$w.id])]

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
def without_b_state:
 del(.job_evidence,.unresolved_missed,.discarded,.direct_retry_evidence.retry_event_ordinals) |
 .miss_events|=map(del(.resolution));
def physical($w;$p;$i):
 ($w.gold|index(16))+1 as $home |
 (reduce ([[$home,($w.assistant_live-1)],[$home+1,$w.assistant_live]]+
    (if $i==0 and $p.job_open!=null then [[2,$w.opener.is_at]] else [] end))[] as [$j,$a]
    ($w.copy_sources;.[$j]=$a)) as $sources |
 first(range(0;($sources|length)) as $j | select($sources[$j]!=null and $p.steps[$j].source!=$sources[$j])|
   {index:$j,expected_source:$sources[$j],actual_source:$p.steps[$j].source,expected_token:$w.gold[$j],actual_token:$p.reply[$j]})//null;
def check($w;$n;$q;$r;$sc):
 $w.id as $id | $n.baseline.passes[0] as $n0 | $q.baseline.passes[0] as $q0 | $r.baseline.passes[0] as $p |
 ($w.gold|index(16))+2 as $k | ($w.assistant_live-1) as $you | $w.assistant_live as $live |
 ($n0|authentic($w)) as $job | ($n0|copied($w)) as $copied |
 ($job and $copied and $n0.steps[$k-1].source==$you and $n0.steps[$k-1].emitted==617) as $Aop |
 ($Aop and [$n0.steps[$k].source,$n0.steps[$k].emitted,$n0.steps[$k].incoming_cursor]==[$you,617,$you]) as $A |
 ($arm|IN("next","both","next-wrong")) as $testA | $p.assistant_successor as $a |
 ($q0|eligible($w;$q0)) as $eligible | ($q0|outstanding) as $previous |
 ($arm|IN("evidence","both","evidence-wrong","evidence-stale")) as $testB | $p.job_evidence as $b |
 need($r.home_locator==$n.home_locator and ($r.baseline|policy) and
   (all($r.baseline.passes[]; .job_open==null or authentic($w))) and
   ($r.baseline.passes[1]==null or $r.baseline.passes[1]==$n.baseline.passes[1]);
   "invalid selection, inherited opener or changed fallback at "+$id) |
 need(if $testA and $A then $a!=null and
   [$a.index,$a.opener_index,$a.turn_start,$a.turn_end,$a.incoming_cursor,$a.lookup_cursor,$a.native_source,$a.native_token,$a.expected_source,$a.expected_token]==
   [$k,($k-1),$w.assistant[0],$w.assistant[1],$you,$you,$you,617,$live,2097] and
   $p.steps[:$k]==$n0.steps[:$k] and $p.steps[$k].proposal_raw==$n0.steps[$k].proposal_raw and
   $a.offered_token==2097 and $w.prompt[$a.offered_source]==2097 and
   (if $arm=="next-wrong" then $a.offered_source==$w.home.value_start-2 and $a.status=="wrong_address" and
     ($p|del(.assistant_successor))==$n0
    else $a.offered_source==$live and $a.status=="latched" and $p.steps[$k].raw[16:21]==[3,0,0,0,0] and
      [$p.steps[$k].action,$p.steps[$k].source,$p.steps[$k].emitted]==["assistant_next",$live,2097] and
      ($p.steps[$k+1]==null or $p.steps[$k+1].incoming_cursor==$live) end)
   else $a==null end; "invalid assistant offer, cursor, prefix or original source at "+$id) |
 need(if $testB then
   ($p|without_b_state)==($q0|without_b_state) and
   (if $job and $copied and ($eligible|length)>0 then
      $b!=null and [$b.index,$b.job_entry_start,$b.period_source,$b.copy_verified,$b.expected_source,$b.expected_token]==
      [2,$w.job[0],$w.job[1],true,$w.opener.is_at,435] and $b.offered_token==435 and $w.prompt[$b.offered_source]==435 and
      (if $arm=="evidence-wrong" then $b.status=="wrong_address" and $b.offered_source==$w.opener.neutral_is_at and $b.resolved_ordinals==[]
       elif $arm=="evidence-stale" then $b.status=="stale" and $b.offered_source==$w.opener.is_at and $b.resolved_ordinals==[]
       else $b.status=="accepted" and $b.offered_source==$w.opener.is_at and $b.resolved_ordinals==$eligible end) and
      $b.offered_index==(if $arm=="evidence-stale" then 1 else 2 end) and
      [$b.events[].ordinal]==$eligible and all($b.events[]; .form==$q0.miss_events[.ordinal].form and .outcome==$b.status) and
      $b.outstanding_ordinals==($p|outstanding) and
      all(range(0;($p.miss_events|length)); . as $i |
        $p.miss_events[$i].resolution==(if ($b.resolved_ordinals|index($i))!=null then "job_opener_alternative" else $q0.miss_events[$i].resolution end))
    else $b==null and $p==$q0 end)
   else $b==null end;"invalid job evidence, altered generation or unrelated miss disposition at "+$id) |
 need(if $arm=="native" or (($testA|not) or ($A|not)) and ($testB|not) then $r==$n
   elif $arm=="next-wrong" then ($r|del(.baseline.passes[0].assistant_successor))==$n
   elif ($arm|IN("evidence-wrong","evidence-stale")) then ($r|del(.baseline.passes[0].job_evidence))==$n
   else true end;"changed native or rejected/unreached control at "+$id) |
 ($sc.attempts|to_entries|map(.key as $i|.value|physical($w;$r.baseline.passes[$i];$i) as $err|
   .+{first_address:$err,original_exact:(.literal_exact and $err==null),
   first_either:([.literal_first_wrong,$err]|map(select(.!=null))|min_by(.index))})) as $attempts |
 {id:$id,fact:$w.fact,wording:$w.wording,question:$w.question,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,pair:$w.pair,
  expected:$sc.expected_reply,attempts:$attempts,retry:$sc.retry,assistant_opportunity:$Aop,duplicate:$A,
  assistant_offer:$a,job_opener_authenticated:$job,job_copied:$copied,eligible_events:$eligible,
  evidence:$b,previous_outstanding:$previous,outstanding:($p|outstanding),
  miss_events:[$p.miss_events|to_entries[]|{ordinal:.key,index:.value.index,form:.value.form,entry:.value.entry,
    incoming:.value.decision.incoming_cursor,failure:.value.dependency.failure,resolution:.value.resolution}],
  first_home:[$p.steps[$k-1:$k+3][]|{index,source,emitted,incoming_cursor,action}]};
($native[0]|INDEX(.id)) as $n | ($peer[0]|INDEX(.id)) as $q | ($raw[0]|INDEX(.id)) as $r | ($scores[0]|INDEX(.id)) as $s |
[.[] as $w|check($w;$n[$w.id];$q[$w.id];$r[$w.id];$s[$w.id])]

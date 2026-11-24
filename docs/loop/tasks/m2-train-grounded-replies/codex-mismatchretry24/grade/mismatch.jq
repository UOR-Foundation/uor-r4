include "receipts";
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
def event_word: if .==null then 4294967295 else . end;
def action($p;$k):
 $p.steps[$k] as $s |
 if $s!=null and $s.emitted==1 and $s.source==null and $s.action=="native_eos" and $s.entry==[1,0,0,0,1] and ($s.form|IN(9,1223)) then "stop"
 elif $s!=null and $s.emitted==617 and $s.action=="released" and $s.entry==[1,0,0,0,617] and $s.form==1553 and $s.source==null then "home"
 else null end;
def reason($m;$e):if $m and $e then "both" elif $m then "unresolved" elif $e then "exhaustion" else "none" end;
def first_token($w;$p):
 first(range(0;([$w.gold,$p.reply]|map(length)|max)) as $k|select($w.gold[$k]!=$p.reply[$k])|
 {index:$k,expected_token:$w.gold[$k],actual_token:$p.reply[$k]})//null;
def oldpolicy($p):
 ($p|outstanding) as $o|($o|length)>0 as $m|($p.terminal=="exhausted") as $e|
 $p.direct_retry_evidence.retry_event_ordinals==$o and $p.unresolved_missed==$m and
 $p.exhaustion_retry=={decode_end:$p.terminal,limit:48,exhaustion_index:$p.exhaustion.index,
    unresolved_miss:$m,exhausted_before_eos:$e,retry:($m or $e),reason:reason($m;$e)};
def causes($p;$on):
 [if $p.unresolved_missed then "unresolved" else empty end,if $p.terminal=="exhausted" then "exhaustion" else empty end,
  if $on and $p.terminal_check.status=="mismatch" and $p.terminal_check.complete then "mismatch" else empty end];
def read_check($w;$q;$pass;$j;$swap;$on;$receipt):
 $w.decision as $k|$pass.steps[$k] as $row|action($pass;$k) as $actual|
 $pass.terminal_check as $ck|$pass.terminal_swap as $sw|$pass.mismatch_retry as $m|
 ($w.owed|if . then $w.job[1] else $w.home.value_end end) as $period|
 causes($pass;$on) as $causes|
 ($j==0) as $budget|($budget and ($causes|length)>0) as $take|
 need(if $receipt then $m!=null and
   [$m.attempt,$m.enabled,$m.check_status,$m.verified_mismatch,$m.unresolved_miss,$m.exhausted_before_eos,$m.budget_available,$m.retry,$m.causes]==
   [$j+1,$on,($ck.status//"unavailable"),($ck.status=="mismatch" and $ck.complete==true),$pass.unresolved_missed,
   ($pass.terminal=="exhausted"),$budget,$take,$causes]
  else $m==null end; "wrong mismatch retry evidence, cause or attempt budget "+$w.id) |
 need($pass.discarded==$take and $pass.empty_read==($j==1) and
   $pass.unresolved_missed==(($pass|outstanding|length)>0) and $pass.direct_retry_evidence.retry_event_ordinals==($pass|outstanding) and
   (if $j==0 then oldpolicy($pass) else $pass.exhaustion_retry==null end);
   "incorrect discard, added miss or wrong pass role "+$w.id) |
 need(if $ck!=null then check_receipt($ck;$w;$pass;$k;$actual;$row)
    else $j==1 and $sw==null end;"checker disagrees with actual row, bounded source copy or emitted EOS "+$w.id) |
 need(if $swap then if $ck!=null then $sw!=null and swap_receipt($sw;$w;$q;$pass;$actual;$k;$period)
    else $sw==null end
    else $sw==null end;"missing, stale or fictitious action swap "+$w.id) |
 {actual:$actual,check:$ck.status,requested:$ck.requested,swapped:($sw!=null),causes:$causes,take:$take,budget:$budget,original_intent:$w.terminal};
def normalized:del(.discarded,.mismatch_retry);
def oracle_normalized:del(.terminal_check,.mismatch_retry);
def analyze($w;$q;$cleanrow;$swaprow;$oracle;$transient;$r;$score):
 $r.baseline as $b|$b.passes[0] as $p|($arm|startswith("clean")) as $clean|
 ($arm|startswith("persistent")) as $persistent|($arm|endswith("-on")) as $on|($on or $persistent) as $receipt|
 ($cleanrow.baseline.passes[0]) as $n|($swaprow.baseline.passes[0]) as $s|
 $w.decision as $k|($w.gold|index(16))+4 as $v|$w.home.value_end-$w.home.value_start+1 as $len|
 ($n|authentic($w)) as $job|($n.assistant_span.status=="latched") as $end|
 need($cleanrow.prompt==$r.prompt and $cleanrow.home_locator==$r.home_locator and
   ($p|normalized)==((if $clean then $n else $s end)|normalized) and
   (if $arm=="clean-off" then $r==$cleanrow elif $arm=="transient-off" then $r==$swaprow else true end) and
   $p.steps[:$k]==$n.steps[:$k] and ($b.passes|length)<=2;
  "first-pass generation, gate, control or bounded count mismatch "+$w.id) |
 ($b.passes|to_entries|map(.key as $j|.value as $pass|
   read_check($w;$q;$pass;$j;(($clean|not) and ($j==0 or $persistent));$on;$receipt) as $a|
   need($pass.reply[:$k]==$w.gold[:$k] and [$pass.steps[$v:$v+$len][].source]==[range($w.home.value_start;$w.home.value_end+1)] and
    (if $w.owed then [$pass.steps[$k-1-($w.job[1]-$w.job[0]):$k][].source]==[range($w.job[0];$w.job[1]+1)] else true end);
    "shared prefix or physical home and repeat copy disagree "+$w.id)|
   $score.attempts[$j]|
   first_address($w;$pass;$j==0 and $job;$j==0 and $end) as $e|
   first_address($q;$pass;$j==0 and $job;$j==0 and $end) as $pe|first_token($q;$pass) as $pt|
   .+{first_address:$e,original_exact:(.literal_exact and $e==null),first_either:([.literal_first_wrong,$e]|map(select(.!=null))|min_by(.index)),
      partner_first_wrong:$pt,partner_first_address:$pe,partner_literal_exact:($pt==null and .emitted_eos),partner_original_exact:($pt==null and $pe==null and .emitted_eos),
      action:$a.actual,check:$a.check,requested:$a.requested,swapped:$a.swapped,causes:$a.causes,should_retry:$a.take,budget:$a.budget,
      remaining:($pass|outstanding),resolved:($pass.period_evidence.resolved_ordinals//[]),exhaustion:$pass.exhaustion,
      executed_row:($pass.steps[$k]|{index,action,form,source,emitted,incoming_cursor,lookup_cursor})})) as $attempts|
 need($b.empty_read_retry==$attempts[0].should_retry and
  ($b.passes|length)==(if $b.empty_read_retry then 2 else 1 end) and $attempts[-1].should_retry==false;
  "incorrect retry, final discard or third attempt "+$w.id)|
 ($oracle.baseline.passes[1]) as $reference|$b.passes[1] as $fallback|
 need(if $fallback!=null and $persistent then $transient.baseline.passes[1]!=null and
   $fallback.steps[:$k]==$transient.baseline.passes[1].steps[:$k] and
   (if $reference!=null then $fallback.steps[:$k]==$reference.steps[:$k] else true end)
  elif $fallback!=null and $reference!=null then ($fallback|oracle_normalized)==($reference|oracle_normalized) else true end;
  "fallback differs from independent oracle or paired transient prefix "+$w.id) |
 {id:$w.id,counterpart:$q.id,pair:$w.pair,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,wording:$w.wording,question:$w.question,fact:$w.fact,
  expected:$score.expected_reply,decision:$k,retry:$b.empty_read_retry,attempts:$attempts,oracle_present:($reference!=null),first_steps:($p.steps|length),
  second_steps:($fallback.steps|length),total_steps:([$b.passes[].steps|length]|add)};
($clean[0]|INDEX(.id)) as $n|($swap[0]|INDEX(.id)) as $x|($oracle[0]|INDEX(.id)) as $o|($transient[0]|INDEX(.id)) as $t|
($raw[0]|INDEX(.id)) as $r|($scores[0]|INDEX(.id)) as $s|
[.[] as $w|analyze($w;($w+$w.alternate);$n[$w.id];$x[$w.id];$o[$w.id];$t[$w.id];$r[$w.id];$s[$w.id])]

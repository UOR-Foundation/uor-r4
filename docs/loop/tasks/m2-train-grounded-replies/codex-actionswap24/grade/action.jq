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
def fixed_retry($b):
 $b.passes[0] as $p | ($p|outstanding) as $o | ($o|length)>0 as $m | ($p.terminal=="exhausted") as $e |
 $p.direct_retry_evidence.retry_event_ordinals==$o and $p.unresolved_missed==$m and
 $p.exhaustion_retry=={decode_end:$p.terminal,limit:48,exhaustion_index:$p.exhaustion.index,
    unresolved_miss:$m,exhausted_before_eos:$e,retry:($m or $e),reason:reason($m;$e)} and
 $b.empty_read_retry==($m or $e) and $p.discarded==$b.empty_read_retry and
 ($b.passes|map(.empty_read))==(if $b.empty_read_retry then [false,true] else [false] end) and
 all($b.passes[1:][];.exhaustion_retry==null and .discarded==false and .terminal_swap==null and .terminal_check==null);
def first_token($w;$p):
 first(range(0;([$w.gold,$p.reply]|map(length)|max)) as $k|select($w.gold[$k]!=$p.reply[$k])|
 {index:$k,expected_token:$w.gold[$k],actual_token:$p.reply[$k]})//null;
def score_row($w;$q;$n;$peer;$r;$sc):
 $w.id as $id|$w.decision as $k|$r.baseline as $b|$b.passes[0] as $p|$n.baseline.passes[0] as $clean|
 ($arm|IN("swap","swap-check")) as $swap|($arm|IN("check","swap-check")) as $observe|
 ($clean|authentic($w)) as $job|($clean.assistant_span.status=="latched") as $end|
 ($w.gold|index(16))+4 as $v|$w.home.value_end-$w.home.value_start+1 as $len|
 ($k-1) as $edge| $p.steps[$k] as $row | $p.steps[$edge] as $prev|
 ($w.owed|if . then $w.job[1] else $w.home.value_end end) as $period|
 action($p;$k) as $actual|action($clean;$k) as $ordinary|$p.terminal_swap as $sw|$p.terminal_check as $chk|
 need($r.prompt==$n.prompt and $r.home_locator==$n.home_locator and fixed_retry($b) and
  ($r|del(.baseline.passes[0].terminal_check))==$peer and
  (if $arm=="clean" then $r==$n else true end);
  "observer changed generation, evidence, retry or returned pass "+$id) |
 need($p.steps[:$k]==$clean.steps[:$k] and $p.reply[:$k]==$w.gold[:$k] and
   [$p.steps[$v:$v+$len][].source]==[range($w.home.value_start;$w.home.value_end+1)] and
   (if $w.owed then [$p.steps[$edge-($w.job[1]-$w.job[0]):$edge+1][].source]==[range($w.job[0];$w.job[1]+1)] else true end) and
   $prev.source==$period and $prev.emitted==16 and $ordinary==$w.terminal;
  "shared stem, original home, owed repeat or clean action disagreement "+$id) |
 need(if $swap and $sw!=null then swap_receipt($sw;$w;$q;$p;$actual;$k;$period)
   elif $swap then $sw==null and ($p|del(.terminal_check))==$clean
   else $sw==null end;"invalid inversion or original/effective action receipt "+$id) |
 need(if $observe then check_receipt($chk;$w;$p;$k;$actual;$row)
   else $chk==null end;"invalid checker row, source or consistency receipt "+$id) |
 ($sc.attempts|to_entries|map(.key as $j|.value|$b.passes[$j] as $a|
   first_address($w;$a;$j==0 and $job;$j==0 and $end) as $e|
   first_address($q;$a;$j==0 and $job;$j==0 and $end) as $pe|first_token($q;$a) as $pt|
   .+{first_address:$e,original_exact:(.literal_exact and $e==null),first_either:([.literal_first_wrong,$e]|map(select(.!=null))|min_by(.index)),
    partner_first_wrong:$pt,partner_first_address:$pe,partner_literal_exact:($pt==null and .emitted_eos),partner_original_exact:($pt==null and $pe==null and .emitted_eos),
    actual_action:action($a;$k),boundary:($a.steps[$k]|{index,action,form,entry,source,emitted,incoming_cursor,lookup_cursor}),exhaustion:$a.exhaustion})) as $attempts |
 {id:$id,counterpart:$q.id,fact:$w.fact,wording:$w.wording,question:$w.question,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,pair:$w.pair,
  expected:$sc.expected_reply,attempts:$attempts,retry:$b.empty_read_retry,decision:$k,original_action:$w.terminal,partner_action:$q.terminal,ordinary:$ordinary,
  actual:$actual,wrong:($actual!=null and $actual!=$w.terminal),swap:$sw,check:$chk,reason:$p.exhaustion_retry.reason,
  remaining:($p|outstanding),period_resolved:($p.period_evidence.resolved_ordinals//[]),
  unresolved_events:[$p.miss_events|to_entries[]|select(.value.resolution=="unresolved")|{ordinal:.key,index:.value.index,form:.value.form,failure:.value.dependency.failure}],
  native_status:{terminal:$p.terminal,reported_pending:$p.role_handoff.pending_action.status,home_end:$p.fourth_home.eos_release.status,original_missed:$p.missed,
    unresolved:$p.unresolved_missed,exhausted:$p.exhaustion_retry.exhausted_before_eos,discard:$p.discarded},
  indicated:($chk!=null and $chk.status=="mismatch"),observer_class:(if $chk==null then "absent" else $chk.status end),
  first_steps:($p.steps|length),second_steps:($b.passes[1].steps|length),total_steps:([$b.passes[].steps|length]|add)};
(.|INDEX(.id)) as $windex|($native[0]|INDEX(.id)) as $n|($peer[0]|INDEX(.id)) as $q|($raw[0]|INDEX(.id)) as $r|($scores[0]|INDEX(.id)) as $s|
[.[] as $w|score_row($w;($w+$w.alternate);$n[$w.id];$q[$w.id];$r[$w.id];$s[$w.id])]

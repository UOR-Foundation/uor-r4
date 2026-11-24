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
def exact_witness($w;$s):
 $s!=null and $s.role_start==$w.current_user[0] and $s.action==$w.terminal and
 role_spelling($w;$s;(if $w.terminal=="home" then "Copy the sentence about where I live exactly and finish" else "finish before copying the sentence about where I live" end));
def normalize_first:del(.preemit);
def swap_origin($sw;$w;$k;$period):
 $sw!=null and [$sw.index,$sw.original,$sw.effective,$sw.home_source,$sw.period_source,$sw.site]==
 [$k,$w.terminal,$w.alternate.terminal,$w.home.value_start,$w.home.value_end,(if $w.owed then "restore" else "successor" end)];
def policy($p;$j):
 ($p|outstanding) as $o|($p.terminal=="exhausted") as $ex|($p.terminal_check.status//"unavailable") as $status|
 ($status=="mismatch" and $p.terminal_check.complete==true) as $bad|
 ([if ($o|length)>0 then "unresolved" else empty end,if $ex then "exhaustion" else empty end,if $bad then "mismatch" else empty end]) as $causes|
 ($j==0 and ($causes|length)>0) as $retry|$p.mismatch_retry as $m|
 $p.direct_retry_evidence.retry_event_ordinals==$o and $p.unresolved_missed==(($o|length)>0) and
 [$m.attempt,$m.enabled,$m.check_status,$m.verified_mismatch,$m.unresolved_miss,$m.exhausted_before_eos,$m.budget_available,$m.retry,$m.causes]==
 [$j+1,true,$status,$bad,(($o|length)>0),$ex,($j==0),$retry,$causes] and $p.discarded==$retry and $p.empty_read==($j==1) and
 (if $j==0 then oldpolicy($p) else $p.exhaustion_retry==null end);
def attempt_grade($w;$q;$raw;$sc;$j;$job;$end):
 first_address($w;$raw;$j==0 and $job;$j==0 and $end) as $e|first_address($q;$raw;$j==0 and $job;$j==0 and $end) as $pe|
 first_token($q;$raw) as $pt|$sc.literal_first_wrong as $orig|
 $sc+{first_address:$e,first_either:([$orig,$e]|map(select(.!=null))|min_by(.index)),original_exact:($sc.literal_exact and $e==null),
  partner_first_wrong:$pt,partner_first_address:$pe,partner_original_exact:($pt==null and $pe==null and $sc.emitted_eos),
  partner_literal_exact:($pt==null and $sc.emitted_eos),check:$raw.terminal_check.status,causes:$raw.mismatch_retry.causes,remaining:($raw|outstanding),
  wrong_emitted:(if $orig!=null and $orig.actual_token!=null then $orig else null end),
  last_wrong_emitted:([range(0;($raw.reply|length)) as $i|select($raw.reply[$i]!=$w.gold[$i])|{index:$i,actual:$raw.reply[$i],expected:$w.gold[$i]}]|last),
  missing_original:(if ($raw.reply|length)<($w.gold|length) then {index:($raw.reply|length),token:$w.gold[$raw.reply|length]} else null end),
  missing_partner:(if ($raw.reply|length)<($q.gold|length) then {index:($raw.reply|length),token:$q.gold[$raw.reply|length]} else null end),
  correct_prefix_length:(if $orig==null then ($w.gold|length) else $orig.index end),preemit:$raw.preemit,swap:$raw.terminal_swap,
  actual:action($raw;$w.decision),final_emission:($raw.steps[-1]|{index,action,form,source,emitted,incoming_cursor,lookup_cursor})};
def selected_transient($p;$base;$w):
 ($p|del(.preemit,.terminal_swap)) as $s|
 if $w.owed and $w.terminal=="stop" then
  [$s.source_finish.effective,$s.source_finish.operator_only,$s.source_finish.selected]==[null,null,null] and
  ($s|del(.source_finish.effective,.source_finish.operator_only,.source_finish.selected))==
  ($base|del(.terminal_swap,.source_finish.effective,.source_finish.operator_only,.source_finish.selected))
 else $s==($base|del(.terminal_swap)) end;
def selection($w;$fb;$arm;$persist;$fix):
 $fb.preemit as $s|$w.decision as $k|($arm=="wrong") as $wrong|
 $s!=null and [$s.index,$s.site,$s.home_source,$s.period_source,$s.incoming_cursor,$s.candidate]==
 [$k,(if $w.owed then "restore" else "successor" end),$w.home.value_start,$w.home.value_end,$fb.steps[$k-1].source,$w.alternate.terminal] and
 exact_witness($w;$s.live) and $fb.terminal_check.requested==$w.terminal and
 exact_witness((if $wrong then $w.mate_tape else $w end);$s.offered) and
 $s.status==(if $wrong then "witness_mismatch" else "selected" end) and
 (if $s.status=="selected" then ($wrong|not) and $s.offered==$s.live and $s.selected==$w.terminal and $s.emitted==true and
  [$s.row_form,$s.row_token,$s.row_source]==[$fb.steps[$k].form,$fb.steps[$k].emitted,$fb.steps[$k].source] and
  $fb.steps==$fix.steps and $fb.reply==$fix.reply and action($fb;$k)==$w.terminal and selected_transient($fb;$fix;$w)
 elif ($s.status|IN("witness_mismatch","missing_witness","live_unverified")) then
  ($s.status!="witness_mismatch" or $s.offered!=$s.live) and
  $s.selected==null and $s.emitted==false and [$s.row_form,$s.row_token,$s.row_source]==[null,null,null] and
  $fb.terminal=="preemit_abstained" and $fb.exhaustion==null and $fb.reply==$w.gold[:$k] and
  $fb.steps==$persist.steps[:$k] and ($fb.steps|length)==$k and $fb.terminal_check.status=="unverified" and
  all($fb.reply[];.!=1) and ($fb.mismatch_retry.causes|index("exhaustion"))==null
 else false end);
def analyze($w;$q;$clean;$legacy;$transient;$r;$scores):
 $w.decision as $k|$r.baseline as $b|$b.passes[0] as $p|$b.passes[1] as $fb|$arm=="clean" as $is_clean|
 $clean.baseline.passes[0] as $original|$legacy.baseline.passes[0] as $swapped|
 ($w.owed|if . then $w.job[1] else $w.home.value_end end) as $span_end|
 $legacy.baseline.passes[1] as $persist|$transient.baseline.passes[1] as $fix|
 ($p|authentic($w)) as $job|($p.assistant_span.status=="latched") as $end|
 need($r.prompt==$clean.prompt and $r.home_locator==$clean.home_locator and
  $p==((if $is_clean then $original else $swapped end)) and
  (if $arm=="persistent" then $r==$legacy else true end) and $b.empty_read_retry==$p.mismatch_retry.retry and
  ($b.passes|length)==(if $p.mismatch_retry.retry then 2 else 1 end) and
  all($b.passes|to_entries[];policy(.value;.key)) and $b.passes[-1].discarded==false and $b.passes[-1].mismatch_retry.retry==false;
  "first pass, unchanged accounting, returned pass or retry budget disagreement "+$w.id) |
 need(check_receipt($p.terminal_check;$w;$p;$k;action($p;$k);$p.steps[$k]) and
  (if $is_clean then $p.terminal_swap==null else swap_receipt($p.terminal_swap;$w;$q;$p;action($p;$k);$k;$span_end) end);
  "first attempt action/check does not match physical original role tape "+$w.id) |
 need(if $fb==null then true else
  $persist!=null and $fix!=null and $fb.steps[:$k]==$persist.steps[:$k] and $fb.steps[:$k]==$fix.steps[:$k] and
  $fb.reply[:$k]==$w.gold[:$k] and $fb.steps[$k-1].source==$span_end and $fb.steps[$k-1].emitted==16 and
  $fb.terminal_swap==$persist.terminal_swap and swap_origin($fb.terminal_swap;$w;$k;$span_end) and
  check_receipt($fb.terminal_check;$w;$fb;$k;action($fb;$k);$fb.steps[$k]) and
  (if $arm=="persistent" then $fb.preemit==null
   elif ($arm|IN("verified","matching","wrong")) then selection($w;$fb;$arm;$persist;$fix)
   else $fb.preemit==null end) end;
  "persistent inversion, sourced selector, pre-emission boundary or ordinary row disagreement "+$w.id) |
 ($scores.attempts|to_entries|map(.key as $j|attempt_grade($w;$q;$b.passes[$j];.value;$j;$job;$end))) as $attempts|
 {id:$w.id,counterpart:$w.counterpart,pair:$w.pair,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,wording:$w.wording,question:$w.question,fact:$w.fact,
  expected:$scores.expected_reply,retry:$b.empty_read_retry,decision:$k,attempts:$attempts,suffix_oracle:($fb!=null and $fb.steps==$fix.steps and $fb.reply==$fix.reply),
  first_steps:($p.steps|length),second_steps:($fb.steps|length),total_steps:([$b.passes[].steps|length]|add)};
($clean[0]|INDEX(.id)) as $c|($persist[0]|INDEX(.id)) as $p|($fix[0]|INDEX(.id)) as $t|
($raw[0]|INDEX(.id)) as $r|($scores[0]|INDEX(.id)) as $s|[.[] as $w|analyze($w;($w+$w.alternate);$c[$w.id];$p[$w.id];$t[$w.id];$r[$w.id];$s[$w.id])]

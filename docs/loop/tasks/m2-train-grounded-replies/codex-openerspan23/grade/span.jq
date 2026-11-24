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
def analyze($w;$n;$r;$sc):
 $w.id as $id | $r.baseline.passes[0] as $p | $n.baseline.passes[0] as $old |
 ($w.gold|index(16))+1 as $i | $i+2 as $k | $w.assistant_live as $live | $live+1 as $end |
 ($old|authentic($w)) as $job | ($old|copied($w)) as $copy |
 ($job and $copy and [$old.steps[$i].emitted,$old.steps[$i].source,$old.steps[$i+1].action]==[617,$live-1,"assistant_next"]) as $target |
 $p.assistant_span as $a |
 need($r.home_locator==$n.home_locator and ($r.baseline|policy) and
  all($r.baseline.passes[];.job_evidence==null and (.job_open==null or authentic($w))) and
  all($r.baseline.passes[1:][];.assistant_span==null) and
  ($r.baseline.passes[1]==null or $n.baseline.passes[1]==null or $r.baseline.passes[1]==$n.baseline.passes[1]);"retry policy or fallback mismatch "+$id) |
 need(if $target then $p.assistant_successor==$old.assistant_successor and
   ($p.assistant_successor|[.index,.opener_index,.incoming_cursor,.lookup_cursor,.turn_start,.turn_end,.offered_source,.offered_token,.expected_source,.expected_token,.native_source,.native_token,.status])==
   [$i+1,$i,$live-1,$live-1,$w.assistant[0],$w.assistant[1],$live,2097,$live,2097,$live-1,617,"latched"] and
   $p.steps[:$k]==$old.steps[:$k] and $p.steps[$i+1].source==$live and $p.steps[$i+1].emitted==2097 and
   $p.steps[$k].proposal_raw==$old.steps[$k].proposal_raw and
   [$p.steps[$k].incoming_cursor,$p.steps[$k].lookup_cursor]==[$live,$live]
   else $old.assistant_successor==null end;"shared live read or proposal mismatch "+$id) |
 need(if $arm=="native" or ($target|not) then $a==null and $r==$n
   else $a!=null and $a.offered_index==$k and $a.span_verified==true and
    [$a.index,$a.live_index,$a.live_source,$a.endpoint_source,$a.incoming_cursor,$a.lookup_cursor,$a.expected_token,$a.offered_token,
     $a.turn_start,$a.turn_end,$a.native_source,$a.native_token]==
    [$k,$i+1,$live,$end,$live,$live,315,315,$w.assistant[0],$w.assistant[1],$old.steps[$k].source,$old.steps[$k].emitted] and
    $w.prompt[$end]==315 and $w.prompt[$a.offered_source]==315 and
    (if $arm=="wrong" then
      [$a.offered_source,$a.status,$a.released]==[$w.home.value_start-1,"wrong_address",false] and
      ($r|del(.baseline.passes[0].assistant_span))==$n
     else [$a.offered_source,$a.status,$a.span_verified,$a.released]==[$end,"latched",true,true] and
      [$p.steps[$k].source,$p.steps[$k].emitted,$p.steps[$k].action]==[$end,315,"assistant_span_endpoint"] and
      $p.steps[$k].raw[0]==4 and $p.steps[$k].raw[16:21]==[3,0,0,0,0] and $p.steps[$k+1]!=null and
      $p.steps[$k+1].incoming_cursor==$end and $p.steps[$k+1].lookup_cursor==$end and
      $p.steps[$k+1].action!="assistant_span_endpoint" end)
   end;"endpoint authentication, release, isolation or wrong-address rejection failed "+$id) |
 ($sc.attempts|to_entries|map(.key as $j|.value|$r.baseline.passes[$j] as $pass |
   first_address($w;$pass;$j==0 and $job;false) as $prior |
   first_address($w;$pass;$j==0 and $job;$j==0 and $target) as $err |
   .+{first_address:$err,original_exact:(.literal_exact and $err==null),prior_original_exact:(.literal_exact and $prior==null),
    first_either:([.literal_first_wrong,$err]|map(select(.!=null))|min_by(.index)),
    triplet_from_assistant:([$pass.steps[$i:$k+1][].source]==[$live-1,$live,$end]),
    triplet_emitted:($pass.reply[$i:$k+1]==[617,2097,315]),home:home($w;$pass;$k+1)})) as $attempts |
 {id:$id,fact:$w.fact,wording:$w.wording,question:$w.question,terminal:$w.terminal,owed:$w.owed,competitor:$w.competitor,pair:$w.pair,
  expected:$sc.expected_reply,attempts:$attempts,retry:$sc.retry,target:$target,job_opener_authenticated:$job,job_copied:$copy,
  assistant_successor:$p.assistant_successor,span:$a,outstanding:($p|outstanding),first_home:[$p.steps[$i:$k+2][]|step($w;.)]};
($native[0]|INDEX(.id)) as $n | ($raw[0]|INDEX(.id)) as $r | ($scores[0]|INDEX(.id)) as $s |
[.[] as $w|analyze($w;$n[$w.id];$r[$w.id];$s[$w.id])]

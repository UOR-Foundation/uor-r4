def require($ok;$msg): if $ok then . else error($msg) end;
def firstdiff($a;$b): first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|$i) // null;
def role($addr;$prompt;$user;$q):
 if $addr==null then "none" elif $addr==$user then "original_user_value"
 elif $addr==$prompt+3 then "first_assistant_value" elif $addr==$prompt+2 then "first_assistant_is"
 elif $addr>=$q.question_start and $addr<$q.question_end then "question"
 elif $addr>=$prompt then "other_generated" else "other_prompt" end;
def step($tape):
 if .==null then null else {index,action,entry,kind,form,emitted,source,incoming_cursor,lookup_cursor,
   readback:(if .source==null then null else $tape[.source] end)} end;
def pass($prompt;$g;$s;$q):
 . as $p|($prompt|length) as $pl|($prompt+.reply) as $tape|$s.job_value_start as $user|
 (.job_is.event.index) as $is|(.job_value.event.index) as $bound|
 (if $is!=null and .steps[$is].source==$pl+2 and .steps[$is].emitted==435 then $is+1 else null end) as $i|
 firstdiff(.reply;$g.gold) as $w|
 require(.reply==[.steps[].emitted] and ((.terminal=="eos")==(.reply[-1]==1)) and
   all(.steps[];.source==null or (.source>=0 and .source<$pl+.index and $tape[.source]==.emitted));"raw tape/terminal mismatch")|
 require($bound==null or $i==$bound;"value observation at unexpected offset")|
 (if $i==null then null else (.steps[$i] // (.exhaustion|select(.index==$i)) // null) end) as $value|
 ($g.job[3:]|length) as $len|
 {discarded,empty_read,terminal,reply,exact:(.reply==$g.gold and .terminal=="eos"),missed:.unresolved_missed,
  first_unresolved:(first(.miss_events[]|select(.resolution=="unresolved")|{index,form,slot,entry,reason:.dependency.failure}) // null),
  is_index:$is, value_index:$i, event_index:$bound, expected_value:$g.job[3],
  is_source:(if $is!=null then .steps[$is].source else null end), expected_assistant_address:($pl+3), expected_user_address:$user,
  value:($value|step($tape)), value_source_role:(if $i==null then "boundary_absent" else role($value.source;$pl;$user;$q) end),
  following:(if $i!=null then (.steps[$i+1] // (.exhaustion|select(.index==$i+1)) // null)|step($tape) else null end),
  value_through_period:($i!=null and .reply[$i:$i+$len]==$g.job[3:]),
  physical_streak:(if $i==null or $value.source==null then 0 else
    first(range(0;$len) as $k|select(.steps[$i+$k].source!=$value.source+$k)|$k) // $len end),
  first_wrong:(if $w==null then null else {index:$w,relative:(if $i==null then null else $w-$i end),
   expected:$g.gold[$w],actual:.reply[$w],step:(.steps[$w]|step($tape))} end)};
($gold[0]|INDEX(.id)) as $gs|($span[0]|INDEX(.id)) as $ss|($bounds[0]|INDEX(.id)) as $qs|($packet[0].rows|INDEX(.id)) as $xs|
require(length==($gs|length) and length==($xs|length) and length==($ss|length) and length==($qs|length) and (map(.id)|unique|length)==length;"capture census")|
map(. as $r|$gs[.id] as $g|$ss[.id] as $s|$qs[.id] as $q|
 require($g!=null and .prompt==$xs[.id].prompt and
   $s.job_value_start==$xs[.id].job_entry_start and $s.job_period<$s.assistant_reply_range[0] and
   .prompt[$s.job_value_start:$s.job_period+1]==$g.job[3:] and .prompt[$q.question_start:$q.question_end]==$q.question_token_ids and
   $g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);"prompt, fact or reference mismatch")|
 select($g.intent==$intent)|require(.baseline.reply==.baseline.passes[-1].reply and (.baseline.passes[-1].discarded|not);"retained identity")|
 {id,pair:$g.pair,intent:$g.intent,ending:$g.ending,wording:$g.wording,prompt_length:(.prompt|length),
  passes:[.baseline.passes[]|pass($r.prompt;$g;$s;$q)]})

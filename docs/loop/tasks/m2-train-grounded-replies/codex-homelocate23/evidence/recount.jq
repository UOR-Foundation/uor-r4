def firstdiff($a;$b):
  first(range(0;([$a,$b]|map(length)|max)) as $j|select($a[$j]!=$b[$j])|[$j,$b[$j],$a[$j]]) // null;
def sourced_difference($p;$g;$input):
  ([$g.gold|to_entries[]|select(.value==16)|.key]) as $ends |
  (reduce range(0;($ends|length)) as $k ({};
    (if $k==0 then 0 else $ends[$k-1]+1 end) as $start |
    (if $g.gold[$start]==2997 then $input.job_entry_start elif $g.gold[$start]==617 then $input.home_entry_start
     else error("unexpected gold opener") end) as $source |
    reduce range($start+3;$ends[$k]+1) as $i (.; .[($i|tostring)]=$source+$i-$start-3))) as $sources |
  first(range(0;([$p.reply,$g.gold]|map(length)|max)) as $i|
   $sources[($i|tostring)] as $required | $p.steps[$i].source as $actual |
   select($p.reply[$i]!=$g.gold[$i] or ($required!=null and $required!=$actual)) |
   [$i,$g.gold[$i],$p.reply[$i],$required,$actual]) // null;
def step($p;$i): if $i==null or $p.steps[$i]==null then null else $p.steps[$i]|{index,emitted,source,form,entry,incoming_cursor,lookup_cursor,active_before,active_after,release_armed,release_consumed,action} end;
def measure($p;$g;$in;$assistant):
  $g.gold as $gold | $in.home_entry_start as $home |
  (if $g.terminal_action=="home" then ($gold|length)-($g.home|length)-1 else null end) as $i |
  (if $i!=null then [$g.home[3:][]]|length else 0 end) as $n |
  ($i!=null and ($p.reply|length)>$i and $p.reply[:($i+1)]==$gold[:($i+1)]) as $open |
  (if $i!=null then step($p;$i+1) else null end) as $live |
  (if $i!=null then step($p;$i+2) else null end) as $next |
  (if $i!=null then step($p;$i+3) else null end) as $start |
  ($open and $live.emitted==2097) as $l |
  ($l and $next.emitted==315) as $in_word |
  ($in_word and $start.emitted==$g.home[3] and $start.source==$home) as $entered |
  ($entered and [$p.steps[($i+3):($i+3+$n)][].source]==[range($home;$home+$n)] and
    $p.reply[$i:($i+3+$n)]==$g.home) as $copied |
  firstdiff($p.reply;$gold) as $w | sourced_difference($p;$g;$in) as $sw |
  if ([$p.steps[].emitted]!=$p.reply or $gold==null or $gold[-1]!=1 or ($i!=null and $gold[$i:-1]!=$g.home))
  then error("malformed reference or stream "+$g.id) else
  {wrong:$w,exact:($w==null and $p.terminal=="eos"),physical:($sw==null and $p.terminal=="eos"),physical_wrong:$sw,
   terminal:$p.terminal,gate:$i,opened:$open,live:$l,assistant_live:($l and ($assistant|index($live.source))!=null),
   in_word:$in_word,entered:$entered,copied:$copied,live_step:$live,in_step:$next,entry_step:$start,
   period_step:(if $copied then step($p;$i+2+$n) else null end),
   after_period:(if $copied then step($p;$i+3+$n) else null end)} end;
def hits($prompt;$lo;$hi;$needle):
 [range($lo;$hi-($needle|length)+1) as $i | select($prompt[$i:($i+($needle|length))]==$needle) | $i];
($refs[0]|INDEX(.id)) as $refs|($inputs[0].rows|INDEX(.id)) as $inputs|
.[] | . as $row | $refs[.id] as $g | $inputs[.id] as $in | $row.prompt as $prompt |
($g.first_prompt|length) as $first | ($g.first_reply|length) as $reply |
($first+$reply) as $history | ($history+4) as $user | (($prompt|length)-6) as $last |
(hits($prompt;$user;$last;$g.home[3:])) as $home |
(hits($prompt;4;$first-6;$g.job[3:])) as $job |
([range(0;$reply-2) as $i|select($g.first_reply[$i:($i+3)]==[617,2097,315])|$first+$i+1]) as $assistant |
if $g==null or $in==null or $prompt!=$in.prompt or $prompt[:$history]!=($g.first_prompt+$g.first_reply)
 or $prompt[$history:$user]!=[201,55,2728,28] or $prompt[$last:]!=[201,35,560,652,714,28]
 or $home!=[$in.home_entry_start] or $job!=[$in.job_entry_start] or $g.home[3]!=$g.job[3]
then error("role frame, copied reference or independent value-address matching failed: "+.id) else
($row.baseline.passes // []) as $passes |
if ($passes|length)>0 and $row.baseline.reply!=$passes[-1].reply then error("returned pass mismatch "+.id) else
{id,arm:$arm,stop:$g.terminal_action,order:$g.role_order,owed:$g.owed,user:[$user,$last],home:$home[0],
 home_end:($home[0]+($g.home|length)-4),job:$job[0],first_value_token:$g.home[3],
 first_expected_token:$g.gold[0],locator:$row.home_locator,admitted:(($passes|length)>0),retry:(($passes|length)>1),
 ordinary_exact:($in.ordinary_reply==$g.gold),
 passes:[$passes[]|measure(.;$g;{home_entry_start:$home[0],job_entry_start:$job[0]};$assistant)]} end end

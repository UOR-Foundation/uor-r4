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
   cursor_trace:(if $in_word then [range($i+3;$i+4+$n) as $j|step($p;$j)] else [] end),
   value_read:$p.role_handoff.pending_action.home_value,eos_release:($p.fourth_home.eos_release|if .==null then null else {index,status,overlay_won,actual_token,actual_source} end),span:$p.fourth_home.span,prior_gate:$p.fourth_home.gate,
   read:$p.role_handoff.pending_action.home_live} end;
($refs[0]|INDEX(.id)) as $refs|($inputs[0].rows|INDEX(.id)) as $inputs|
.[] | . as $row | $refs[.id] as $g | $inputs[.id] as $in |
($g.first_prompt|length) as $start | ($g.first_reply|length) as $len |
([range(0;$len-2) as $i|select($g.first_reply[$i:($i+3)]==[617,2097,315])|$start+$i+1]) as $assistant |
if $g==null or $in==null or .prompt!=$in.prompt or .prompt[:($start+$len)]!=($g.first_prompt+$g.first_reply) or
  .baseline.reply!=.baseline.passes[-1].reply then error("history/id mismatch "+.id) else
{id,arm:$arm,stop:$g.terminal_action,order:$g.role_order,owed:$g.owed,home:$in.home_entry_start,job:$in.job_entry_start,assistant:$assistant,
 retry:((.baseline.passes|length)>1),ordinary_exact:($in.ordinary_reply==$g.gold),
 passes:[.baseline.passes[]|measure(.;$g;$in;$assistant)]} end

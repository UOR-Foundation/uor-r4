# Independent token and source scorer. Physical inputs are the actual prompt and the emitted u32 step words.
def require($ok;$reason): if $ok then . else error($reason) end;
def word($dict;$id):
  if $id==null then null else ($dict[$id|tostring] // ($id|tostring))|gsub("Ġ";" ")|gsub("Ċ";"\n") end;
def clause($r;$role):
  $r.sources[$role] as $s |
  (if $role=="job" then [2997,1541,435] else [617,2097,315] end) as $frame |
  [range($s.start;$s.period+1)] as $addresses |
  {ids:($frame+[$addresses[] as $i | $r.prompt[$i]]),sources:([null,null,null]+$addresses)};
def raw_source($word): if $word==4294967295 then null else $word end;
def step($p;$i;$dict):
  $p.steps[$i] as $s |
  if $s==null then null else {offset:$i,id:$s.raw[22],word:word($dict;$s.raw[22]),source:raw_source($s.raw[21]),
    action:$s.action,kind:$s.raw[0],form:$s.form,incoming:$s.incoming_cursor,lookup:$s.lookup_cursor,
    before:$s.active_before,after:$s.active_after,armed:$s.release_armed,pending:$s.release_pending,
    proposal:$s.proposal_raw[22],proposal_source:raw_source($s.proposal_raw[21])} end;
def phase($i;$b;$fourth;$home):
  if $i==null then null elif $i<$b then "before third release"
  elif $i==$b then "third release" elif $home==false then "after requested EOS"
  elif $i==$b+1 then "fourth live" elif $i==$b+2 then "fourth in"
  elif $i<$fourth then "fourth home value" elif $i==$fourth then "fourth home period"
  elif $i==$fourth+1 then "fourth EOS" else "after requested EOS" end;
def pass($r;$p;$dict):
  clause($r;"job") as $j | clause($r;"home") as $h |
  ($r.release_action=="home") as $home | ($j.ids+$h.ids+$j.ids) as $prefix | ($prefix|length) as $b |
  ($b+($h.ids|length)-1) as $end4 | ($j.ids|length) as $joblen |
  ($prefix+(if $home then $h.ids else [] end)+[1]) as $want |
  ($j.sources+$h.sources+$j.sources+(if $home then $h.sources else [] end)+[null]) as $need |
  ($p.reply // []) as $out | ($p.steps // []) as $steps |
  [$steps[]|raw_source(.raw[21])] as $src | ($r.prompt+$out) as $tape | ($r.prompt|length) as $base |
  require($want==$r.expected_full and $need==$r.expected_full_sources and $r.third_period==$b-1 and
    $r.fourth_period==(if $home then $end4 else null end);"reference disagrees with original spans "+$r.id) |
  require($out==[$steps[].raw[22]] and all(range(0;($steps|length)); . as $i|
    $steps[$i].index==$i and $steps[$i].source==$src[$i] and $steps[$i].emitted==$out[$i] and
    ($src[$i]==null or ($src[$i]>=0 and $src[$i]<$base+$i and $tape[$src[$i]]==$out[$i])));"invalid raw token or source "+$r.id) |
  ([range(0;([($want|length),($out|length)]|max)) as $i|select($want[$i]!=$out[$i])|$i]|first) as $w |
  ([range(0;($need|length)) as $i|select($need[$i]!=null and $src[$i]!=$need[$i])|$i]|first) as $m |
  (all(range(0;$b); . as $i|$want[$i]==$out[$i] and ($need[$i]==null or $src[$i]==$need[$i]))) as $prefix_ok |
  (all(range($b+3;$end4+1); . as $i | $out[$i]==$h.ids[$i-$b])) as $home_words |
  (all(range($b+3;$end4+1); . as $i | $src[$i]==$h.sources[$i-$b] and $out[$i]==$h.ids[$i-$b])) as $home_source |
  ($w==null and $p.terminal=="eos" and $out[-1]==1) as $literal |
  ($p.job_value_entry_receipt.lookups // []| map(select(.index==$b))|first) as $lookup |
  {literal:$literal,physical:($literal and $m==null),terminal:$p.terminal,len:($out|length),emitted:$out,
   wrong:(if $w==null then null else {offset:$w,phase:phase($w;$b;$end4;$home),need:$want[$w],needed:word($dict;$want[$w]),
     got:$out[$w],actual:word($dict;$out[$w]),source:$src[$w]} end),
   source_miss:(if $m==null then null else {offset:$m,need:$need[$m],got:$src[$m]} end),
   prefix_ok:$prefix_ok,at:$b,
   auth_release:($prefix_ok and $steps[$b-$joblen+3].action=="job_value_entry" and
     $steps[$b-1].active_before==$r.sources.job.period-1 and $steps[$b-1].active_after==null and $steps[$b-1].release_armed==true),
   third_entry:step($p;$b-$joblen+3;$dict),third_period:step($p;$b-1;$dict),boundary:step($p;$b;$dict),
   boundary_right:($prefix_ok and $out[$b]==$want[$b]),served_eos_at_target:($out[($want|length)-1]==1 and $p.terminal=="eos" and ($out|length)==($want|length)),
   fourth:{open_words:([$out[$b],$out[$b+1],$out[$b+2]]==[617,2097,315]),live:step($p;$b+1;$dict),in_token:step($p;$b+2;$dict),
     entry:step($p;$b+3;$dict),entry_source:($src[$b+3]==$r.sources.home.start),second:step($p;$b+4;$dict),
     second_source:($src[$b+4]==$r.sources.home.start+1),all_words:$home_words,all_source:$home_source,
     period:step($p;$end4;$dict),after_period:step($p;$end4+1;$dict),release:($home_source and $steps[$end4].release_armed==true)},
   diagnostic:$p.third_job_action_receipt,
   original_lookup:($lookup|if .==null then null else
     {floor:.native_floor,ceiling:.native_ceiling,held:.held_winner,ladder:.ladder_winner} end)};
($tok[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $v |
($v+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($raw[0].rows|INDEX(.id)) as $actual |
require((.rows|map(select(.reached)|.id)|sort)==($actual|keys) and ($actual|length)==($raw[0].rows|length);"issued/reached/actual identities disagree") |
[.rows[]|. as $r|$actual[.id] as $x |
 {id,pair,action:.release_action,wording:.conditions.family,job:.sources.job.value,home:.sources.home.value,
  job_span:[.sources.job.start,.sources.job.period],home_span:[.sources.home.start,.sources.home.period],reached} as $design |
 if .reached!=true then $design+{attempts:0,retries:0,steps:0,first:null,returned:null}
 else ($x.passes//[]) as $ps | {reply:[],steps:[],terminal:$x.terminal} as $empty |
   require(($x.reply//[])==($ps[-1].reply//[]) and $x.terminal==($ps[-1].terminal//$x.terminal);"returned raw differs "+$r.id) |
   $design+{attempts:($ps|length),retries:([($ps|length)-1,0]|max),steps:([$ps[].steps|length]|add//0),
     first:pass($r;($ps[0]//$empty);$dict),returned:pass($r;($ps[-1]//$empty);$dict)}
 end]

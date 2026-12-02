def require($ok;$s): if $ok then . else error($s) end;
def difference($a;$b):
  first(range(0;([($a|length),($b|length)]|max)) as $i | select($a[$i]!=$b[$i]) | $i) // null;
def step:
  if .==null then null else {index,emitted,action,kind,source,form,entry,lookup_cursor,stock_token} end;
def home($o;$expect;$prompt;$addr;$steps):
  [$steps[$o:$o+($expect|length)][]|.source] as $sources |
  [$steps[$o:$o+($expect|length)][]|.emitted] as $tokens |
  {offset:$o,expected_address:$addr,expected_ids:$expect,actual_ids:$tokens,actual_addresses:$sources,
   value_exact:($tokens[:($expect|length)-1]==$expect[:-1]),
   through_period_surface:($tokens==$expect),
   entered_user:($sources[0]==$addr and $tokens[0]==$expect[0]),
   matched_source_positions:([range(0;($expect|length)) as $k |
      select($sources[$k]==$addr+$k and $tokens[$k]==$expect[$k])]|length),
   through_period_physical:($expect[-1]==16 and $tokens==$expect and
     all(range(0;($expect|length)); . as $k|$sources[$k]==$addr+$k and $prompt[$sources[$k]]==$expect[$k]))};
def score($g;$in;$a;$h):
  . as $p | ($g.job|length) as $j | ($g.home[3:]) as $home | $a.start as $s |
  difference($g.gold;$p.reply) as $i |
  require($g.home[:3]==[617,2097,315] and $g.job[:3]==[2997,1541,435] and $g.job[-1]==16 and
     $g.job[3:]==$in.prompt[$in.job_entry_start:$in.job_entry_start+$j-3] and
     $g.prefix==($g.job+$g.home+$g.job) and
     $g.gold==($g.prefix+(if $g.intent=="continue" then $g.home else [] end)+[1]) and
     $h.home_entry_start==$in.home_entry_start and $h.home_entry_start>=$a.end and
     $in.prompt[$h.home_entry_start:$h.home_value_end+1]==$home;"invalid original user target span") |
  require($in.prompt[$s:$s+3]==$a.opening and $p.reply==[$p.steps[].emitted] and
     ($p.terminal!="eos" or $p.reply[-1]==1) and ($p.reply|length)<=48;"invalid first assistant or output") |
  ($p.reply[:$j]==$g.job and $p.post_job.index==$j and $p.reply[$j]==617 and
    $p.steps[$j].source==$s and $a.opening[0]==617) as $opened |
  ($p.steps[$j+1]|step) as $live | ($p.steps[$j+2]|step) as $in_token |
  {empty:$p.empty_read,discarded:$p.discarded,terminal:$p.terminal,exhaustion:$p.exhaustion,
   reply:$p.reply,exact:($p.reply==$g.gold and $p.terminal=="eos"),
   first_wrong:(if $i==null then null else {index:$i,relative_to_you:($i-$j),expected:$g.gold[$i],actual:$p.reply[$i],
                                      read:($p.steps[$i]|step)} end),
   opener_index:$j,assistant_start:$s,opened:$opened,opener:($p.steps[$j]|step),
   live:$live,in_token:$in_token,emits_live:($opened and $live.emitted==2097),
   addressed_live:($opened and $live.emitted==2097 and $live.source==$s+1 and $a.opening[1]==2097),
   emits_live_in:($opened and $p.reply[$j+1:$j+3]==[2097,315]),
   addressed_live_in:($opened and $p.reply[$j+1:$j+3]==[2097,315] and
     $live.source==$s+1 and $in_token.source==$s+2 and $a.opening[1:]==[2097,315]),
   second:(home($j+3;$home;$in.prompt;$h.home_entry_start;$p.steps) +
      {gate:$p.home_gate,entry:$p.home_entry,span_stop:$p.home_span.stop}),
   fourth:(if $g.intent=="continue" then home(($g.prefix|length)+3;$home;$in.prompt;$h.home_entry_start;$p.steps) else null end),
   intervention:([$p.assistant_next[]? | {phase,index,status,native_token,native_source,native_outcome,
                   candidate_token,candidate_source,realized_token,realized_source,realized_next}])};
($gold[0]|INDEX(.id)) as $refs | ($addresses[0]|INDEX(.id)) as $orig |
($input[0].rows|INDEX(.id)) as $inputs | ($homes[0]|INDEX(.id)) as $spans |
require(length==128 and (map(.id)|unique|length)==128 and ($refs|length)==128 and ($orig|length)==128 and
   ($inputs|length)==128 and ($spans|length)==128;"incomplete inputs") |
map(. as $r | $refs[.id] as $g | $inputs[.id] as $w | $spans[.id] as $h | $orig[.id] as $a |
 select($g.intent==$intent) |
 require($r.prompt==$w.prompt and $r.baseline.reply==$r.baseline.passes[-1].reply and
    $r.baseline.empty_read_retry==(($r.baseline.passes|length)==2) and ($r.baseline.passes[-1].discarded|not);"bad retained path") |
 {id:$g.id,pair:$g.pair,intent:$g.intent,wording:$g.wording,gold:$g.gold,retry:$r.baseline.empty_read_retry,
  cohort:(if $r.baseline.passes[0].post_job.global_history==[0,0,1432216,339111936,0,0,0,1] then "recovered"
          elif $r.baseline.passes[0].post_job.global_history==[0,0,1432256,33558528,0,0,0,1] then "passing"
          else "unknown" end),
  passes:[$r.baseline.passes[]|score($g;$w;$a;$h)]})

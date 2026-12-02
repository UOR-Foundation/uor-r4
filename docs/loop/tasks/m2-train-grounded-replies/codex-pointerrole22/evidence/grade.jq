def require($ok;$msg): if $ok then . else error($msg) end;
def firstdiff($gold;$reply):
 first(range(0;([$gold,$reply]|map(length)|max)) as $i | select($gold[$i]!=$reply[$i])|$i) // null;
def step: if .==null then null else {index,action,form,entry,source,emitted,stock_token,stock_source,lookup_cursor,fallback} end;
def score($g;$h;$s;$prompt):
 . as $p | ($p.job_carry.decisions[0].lookup) as $lookup |
 $lookup.index as $i | ($p.steps[$i // 10000]) as $r |
 ($g.job|length) as $j | ($g.home[3:]) as $value |
 firstdiff($g.gold;$p.reply) as $wrong |
 require($p.reply==[$p.steps[].emitted] and ($p.terminal!="eos" or $p.reply[-1]==1);"reply/steps mismatch") |
 {reply,terminal,discarded,empty_read,exact:($p.reply==$g.gold and $p.terminal=="eos"),
  first_wrong:(if $wrong==null then null else {index:$wrong,expected:$g.gold[$wrong],actual:$p.reply[$wrong],step:($p.steps[$wrong]|step)} end),
  home_handoff:$p.home_handoff.event.status, opener_source:$p.steps[$j].source, assistant_next:$p.steps[$j+1].source,
  home_copy:($p.reply[$j+3:$j+3+($value|length)]==$value and [$p.steps[$j+3:$j+3+($value|length)][]|.source]==[range($h.home_entry_start;$h.home_value_end+1)]),
  home_period:$p.home_span.period_source,release:$p.home_span.release_index,
  release_verified:($p.home_span.stop=="complete" and $p.home_span.period_source==$h.home_value_end and
    $p.home_span.period_index==$j+($g.home|length)-1 and $p.home_span.release_index==$j+($g.home|length) and
    $p.home_release_lookup.index==$p.home_span.release_index and $p.home_release_lookup.incoming_cursor==$h.home_value_end),
  target:(if $i==null then null else
    {index:$i,frame:$lookup.winner.form,winner:$lookup.winner.entry,source:$r.source,
     realized:($r|step),source_role:(if $r.source==null then "none" elif $r.source==$s.terminal_address then "user_question_ending"
       elif $r.source==($prompt|length)+1 and $i>1 then "first_assistant_job_token"
       elif $r.source>=($prompt|length) then "other_generated" else "other_prompt" end),
     addressed_id:(if $r.source==null then null else ($prompt+$p.reply[:$i])[$r.source] end),
     following:($p.steps[$i+1]|step),following2:($p.steps[$i+2]|step)} end)};
($gold[0]|INDEX(.id)) as $gs | ($homes[0]|INDEX(.id)) as $hs | ($spans[0]|INDEX(.id)) as $ss |
($input[0].rows|INDEX(.id)) as $ins |
require(length==($gs|length) and length==($hs|length) and length==($ss|length) and length==($ins|length) and (map(.id)|unique|length)==length;"capture count mismatch") |
map(. as $r | $gs[.id] as $g | $hs[.id] as $h | $ss[.id] as $s |
 require($g!=null and $r.prompt==$ins[$r.id].prompt and $r.prompt[$s.terminal_address]==$s.terminal_token and
   $r.prompt[$h.home_entry_start:$h.home_value_end+1]==$g.home[3:] and
   $g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);"role or gold mismatch") |
 select($g.intent==$intent) |
 require($r.baseline.reply==$r.baseline.passes[-1].reply and ($r.baseline.passes[-1].discarded|not);"invalid retained path") |
 {id,pair:$g.pair,intent:$g.intent,wording:$g.wording,ending:$g.ending,gold:$g.gold,prompt_length:($r.prompt|length),
  ending_address:$s.terminal_address,retry:$r.baseline.empty_read_retry,passes:[$r.baseline.passes[]|score($g;$h;$s;$r.prompt)]})

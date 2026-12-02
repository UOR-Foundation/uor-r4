def must($condition;$message): if $condition then . else error($message) end;
def firstwrong($a;$b):
 first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|$i) // null;
def step($tape):
 if .==null then null else
 {index,emitted,source,incoming_cursor,lookup_cursor,entry,form,kind,fallback,
  addressed_token:(if .source!=null then $tape[.source] else null end)} end;
def evaluate($r;$g;$h;$s):
 . as $p|($r.prompt+$p.reply) as $tape|($r.prompt|length) as $pl|
 (($g.job|length)+($g.home|length)+2) as $expected|
 (.job_is.event!=null) as $armed|(.job_is.event.index // $expected) as $i|($i-1) as $j|
 (if $armed then (.steps[$i+1] // (.exhaustion | select(.index==$i+1)) // null) else null end) as $value|
 firstwrong($p.reply;$g.gold) as $w|
 must($p.reply==[$p.steps[].emitted] and ($p.terminal!="eos" or $p.reply[-1]==1);"emitted steps/terminal mismatch")|
 must(($p.steps|to_entries|all(.[];.value.index==.key)) and
     all($p.steps[]; .source==null or (.source>=0 and .source<$pl+.index and $tape[.source]==.emitted));"physical read mismatch")|
 {pass:.empty_read,discarded,terminal,exact:(.reply==$g.gold and .terminal=="eos"),
  release:(.home_span.stop=="complete" and .home_span.period_source==$h.home_value_end and .home_span.release_index==$j-1),
  expected_is:$expected, actual_is:.job_is.event.index, boundary_status:(.job_is.event.status // "not_reached"),
  job:(if $armed then .steps[$j]|step($tape) else null end),is_step:(if $armed then .steps[$i]|step($tape) else null end),value:($value|step($tape)),
  value_next:(if $armed then .steps[$i+2]|step($tape) else null end),expected_entry:$g.job[3],
  fixed_job:(.steps[$j].source==$pl+1 and .steps[$j].emitted==$g.job[1] and .steps[$j].entry==[2,7,0,0,0]),
  value_cursor_role:($value.incoming_cursor as $a|if ($armed|not) then "boundary_not_reached" elif $value==null then "no_step" elif $a==null then "none"
    elif $a==$pl+2 then "first_assistant_is" elif $a>=$s.current_user_range[0] and $a<$s.current_user_range[1] then "current_user" elif $a>=$pl then "other_reply" else "other_prompt" end),
  first_wrong:(if $w==null then null else {index:$w,relative_to_is:(if $armed then $w-$i else null end),expected:$g.gold[$w],actual:.reply[$w],step:(.steps[$w]|step($tape))} end)};
($gold[0]|INDEX(.id)) as $gs|($home[0]|INDEX(.id)) as $hs|($span[0]|INDEX(.id)) as $ss|
($input[0].rows|INDEX(.id)) as $xs|
must(length==($gs|length) and length==($xs|length) and length==($hs|length) and length==($ss|length) and (map(.id)|unique|length)==length;"incomplete inputs")|
map(. as $r|$gs[.id] as $g|$hs[.id] as $h|$ss[.id] as $s|
 must($g!=null and .prompt==$xs[.id].prompt and $g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);"reference or prompt mismatch")|
 select($g.intent==$intent)|
 must(.baseline.passes[-1].reply==.baseline.reply and (.baseline.passes[-1].discarded|not);"invalid returned pass")|
 {id,pair:$g.pair,ending:$g.ending,intent:$g.intent,wording:$g.wording,prompt_length:(.prompt|length),value_pair:$g.value_pair,
  passes:[.baseline.passes[]|evaluate($r;$g;$h;$s)]})

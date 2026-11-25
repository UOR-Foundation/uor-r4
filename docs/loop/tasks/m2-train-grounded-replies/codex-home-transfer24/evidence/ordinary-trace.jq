def emitted: map(.words[-1]);
def source:
  if .words[-2]==4294967295 then null else .words[-2] end;
def firstwrong($want;$got): first(range(0;[($want|length),($got|length)]|max) as $n
   |select($want[$n]!=$got[$n])|{at:$n,want:$want[$n],got:$got[$n]}) // null;
def info($s): if $s==null then null else $s|{token:.words[-1],address:source,prior:.held_before_agreement,
  rule:(.agreement//false),pair_proposal:.ladder.token,copy:.ladder.copy} end;
($records|INDEX(.id)) as $byid | ($untraced|INDEX(.id)) as $plain |
[.[] as $r |$byid[$r.id] as $run | ($plain[$r.id].record // null) as $unobserved
 | if (($run.record|del(.turns[]?.question_reader_trace)) != $unobserved) or ($run.exit!=$plain[$r.id].exit)
   then error("observation changed the served reply "+$r.id) else . end
 | $run.record.turns[1] as $turn | $turn.question_reader_trace as $trace
 | ($trace.first // []) as $first | ($trace.retry // $first) as $retained
 | ($retained|emitted) as $ids | ($first|emitted) as $original
 | if $turn!=null and $ids!=$turn.reply_ids then error("trace did not reproduce tokens "+$r.id) else . end
 | firstwrong($r.expected;$ids) as $error | ($error.at // 0) as $pos
 | {id:$r.id,role:$r.role,mode:$mode,reached:($turn!=null),expected:$r.expected,
    first_reply:$original,retained_reply:$ids,first_error:firstwrong($r.expected;$original),retained_error:$error,
    retry:($trace.retry!=null),first_steps:($first|length),retry_steps:(($trace.retry//[])|length),
    first2:info($first[2]),retained2:info($retained[2]),retained3:info($retained[3]),retained4:info($retained[4]),
    at_error:(if $error==null then null else info($retained[$pos]) end),
    first_changes:([$first[]|select(.agreement==true)]|length),changes:([$retained[]|select(.agreement==true)]|length)}]

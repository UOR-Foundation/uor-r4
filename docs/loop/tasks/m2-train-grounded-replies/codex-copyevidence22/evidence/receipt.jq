def evidence($raw):
  . as $m|($raw.steps[.index] // $raw.exhaustion) as $step|
  {index,form,slot,entry,resolution,failure:.dependency.failure,action:$step.action,source:$step.source};
($b[0]|INDEX(.id)) as $scores|
map(. as $r|$scores[.id] as $score|select($score!=null)|
 .baseline.passes as $ps|($ps|length) as $n|
 if ($n!=1 and $n!=2) or $r.baseline.reply!=$ps[-1].reply or $ps[-1].discarded or
   $ps[0].discarded!=($n==2) or any($ps[];.unresolved_missed!=any(.miss_events[];.resolution=="unresolved")) then error("retry or retained reply drift") else . end|
 {id,arm:$arm,pair:$score.pair,ending:$score.ending,intent:$score.intent,retry:($n==2),
 passes:[range(0;$n) as $i|$ps[$i] as $p|$score.passes[$i] as $s|
  [$p.miss_events[]|select(.resolution=="unresolved")|evidence($p)] as $unresolved|
  {exact:$s.exact,terminal:$s.terminal,error:($s.first_wrong|if . then {index,expected,actual} else null end),
   error_action:$s.first_wrong.step.action,error_source:$s.first_wrong.step.source,unresolved:($unresolved|length),first_unresolved:$unresolved[0],is_source:$s.is_source,value:$s.value.source,
   release:$p.job_copy.release,copy_steps:[$p.job_copy.reads[]?|{index,source,token}],
   is_outcome:$p.is_witness.outcome,copy_evidence:$p.copy_evidence,
   accounted:[$p.miss_events[]|select(.resolution!="unresolved")|evidence($p)|select(.action=="job_value_user" or .action=="job_value_advance" or .action=="job_value_copy")] } ]})

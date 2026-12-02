def hist:group_by(.)|map({value:.[0],n:length});
def summary($a;$i):
 map(.arms[$a][$i] as $p|select($p.next_job!=null)|$p.next_job as $n|
 {id,ending,wrong:$p.wrong,job:$n.relation[0],is:$n.relation[1],first_job_address:$n.job_address,
  second_is_address:$n.is_address,question_address:($n.relation[0].source==$n.question_last),
  full:$n.full_relation_to_period,after:$n.after_job,exhaustion:$p.exhaustion,
  next_start:(if $n.full_relation_to_period then $n.after_job.index else null end),
  third_source:$p.third.authenticated,terminal:$p.terminal})|
 {arm:$a,phase:(if $i==0 then "initial" else "returned" end),eligible:length,
  relation:(map([.job.emitted,.is.emitted,.first_job_address,.second_is_address,.question_address])|hist),
  job_entry:(map([.job.entry,.job.form,.job.action])|hist),
  whole_job:(map(.full)|hist),after_job:(map(select(.full)|[.after.emitted,.after.form,.after.action,.third_source])|hist),
  wrong:(map(.wrong)|hist),terminal:(map(.terminal)|hist)};
[("baseline","veto","source","wrong") as $a|(0,-1) as $i|summary($a;$i)]

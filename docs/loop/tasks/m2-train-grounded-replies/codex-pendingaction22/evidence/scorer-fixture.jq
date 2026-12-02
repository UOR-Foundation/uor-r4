# Synthetic scorer-only tapes built from a prior case. Never used by the candidate.
def emit($r;$s;$roles;$p):
 (reduce $roles[] as $role ([]; .+[$r[$role]|to_entries[]|
   {emitted:.value,source:(if .key<3 then null else $s[$role+"_entry_start"]+.key-3 end)}]))+[ {emitted:1,source:null} ]|
 to_entries|map(.value+{index:.key})|
 if $p=="bad-source" then .[3].source=null else . end|
 (if $p=="bad-eos" then .[:-1] else . end) as $steps|
 {terminal:(if $p=="bad-eos" then "exhausted" else "eos" end),steps:$steps,
 reply:[$steps[].emitted],discarded:false,unresolved_missed:false,empty_read:false};
.[0] as $raw|($refs[0]|INDEX(.id))[$raw.id] as $r|($spans[0]|INDEX(.id))[$raw.id] as $s|
[(false,true) as $home|(false,true) as $owed|(false,true) as $append|
 ([$home,$owed,$append]|join("-")) as $id|
 (if $home then ["home","job"] else ["job","home"] end) as $start|
 (if $append then ["home"] else [] end) as $tail|
 (if $owed then ["job"] else [] end) as $job|
 ($start+$job+$tail) as $roles|
 {reference:{id:$id,owed:$owed,order:(if $home then "home_first" else "job_first" end),terminal_action:(if $append then "home" else "stop" end),
   order_pair:([$owed,$append]|join("-")),repeat_pair:([$home,$append]|join("-")),terminal_pair:([$home,$owed]|join("-")),
   job:$r.job,home:$r.home,gold:(([$roles[]|$r[.]]|add)+[1])},
  spans:($s+{id:$id}),
  arms:([("none","job","perfect","bad-source","bad-eos") as $p|
    (if $p=="none" then $start+$tail elif $p=="job" then $start+["job"]+$tail else $roles end) as $run|
     (emit($r;$s;$run;$p)) as $pass|
     {key:$p,value:{id:$id,prompt:$raw.prompt,baseline:{reply:$pass.reply,passes:[$pass]}}}]|from_entries)}]

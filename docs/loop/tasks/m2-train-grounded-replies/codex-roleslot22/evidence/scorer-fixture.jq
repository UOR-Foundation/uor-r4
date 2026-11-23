# A scoring-only factorial. Never sent to either writer binary.
def make($ref;$src;$roles;$mode):
 ([ $roles[] as $role|$ref[$role]|to_entries[]|{emitted:.value,
 source:(if .key<3 then null else $src[$role+"_entry_start"]+.key-3 end)}]+[{emitted:1,source:null}])|to_entries|map(.value+{index:.key})|
 (if $mode=="bad-source" then .[3].source=null elif $mode=="bad-eos" then .[:-1] else . end) as $steps|
 {terminal:(if $mode=="bad-eos" then "exhausted" else "eos" end),steps:$steps,reply:[$steps[].emitted],discarded:false,unresolved_missed:false,empty_read:false};
.[0] as $raw|($refs[0]|INDEX(.id))[$raw.id] as $ref|($spans[0]|INDEX(.id))[$raw.id] as $src|
[(false,true) as $home|("job","home") as $mention|(false,true) as $owed|(false,true) as $append|
 ([$home,$mention,$owed,$append]|join("-")) as $id|
 (if $home then ["home","job"] else ["job","home"] end) as $start|
 ((if $owed then ["job"] else [] end)+(if $append then ["home"] else [] end)) as $tail|
 {reference:{id:$id,order:(if $home then "home_first" else "job_first" end),owed:$owed,mention_first:$mention,
 terminal_action:(if $append then "home" else "stop" end),mention_pair:([$home,$owed,$append]|join("-")),order_pair:([$mention,$owed,$append]|join("-")),
 job:$ref.job,home:$ref.home,gold:(([$start+$tail|.[]|$ref[.]]|add)+[1])},spans:($src+{id:$id}),
 arms:([("job","home","perfect","first-mentioned","bad-eos","bad-source") as $mode|
 (if $mode=="job" or ($mode=="first-mentioned" and $mention=="job") then ["job","home"] elif $mode=="home" or $mode=="first-mentioned" then ["home","job"] else $start end) as $chosen|
 make($ref;$src;$chosen+$tail;$mode) as $pass|{key:$mode,value:{id:$id,prompt:$raw.prompt,baseline:{reply:$pass.reply,passes:[$pass]}}}]|from_entries)}]

def require($check;$why): if $check then . else error($why) end;
. as [$current,$bound,$job,$home] |
($packet[0].cases|INDEX(.id)) as $case |
([$current,$bound,$job,$home]|map(INDEX(.id))) as [$c,$b,$j,$h] |
require(all([$c,$b,$j,$h][]; keys==($case|keys)); "independent four-arm key census") |
[
  $case[] as $r |
  ($r.id) as $id |
  {current:$c[$id].phases,bound:$b[$id].phases,job:$j[$id].phases,home:$h[$id].phases} as $arms |
  ($arms|map(.[0].pending.inference)) as $inference |
  require(($inference|unique|length)==1
    and all($arms[]; all(.[]; .pending.inference==$inference[0]));
    "same repeated-job inference and evidence in every arm and attempt: "+$id) |
  (if $r.order=="job_first" then "job" else "home" end) as $actual |
  (if $actual=="job" then "home" else "job" end) as $swap |
  $r|{id,order,mention_first,mention_pair,order_pair,repeat_pair,terminal_pair,owed,terminal_action,ending,wording,repeat_wording} +
  {correct_raw:$actual,swapped_raw:$swap,arms:($arms+{correct:$arms[$actual],swapped:$arms[$swap]})}
]

def need($ok;$message): if $ok then . else error($message) end;
($source|INDEX(.id)) as $recorded |
([.cases[].id]|sort) as $ids |
need($ids==($recorded|keys) and ($ids|length)==($source|length);
  "Recorded release source census differs from the ordinary packet") |
.cases |= map(
  . as $row |
  {start:.bounds.job[0],token:$row.prompt[.bounds.job[0]]} as $job |
  {start:.bounds.home[0],token:$row.prompt[.bounds.home[0]]} as $home |
  (if .preserved_successor==true then
    (if .owed then "job" else "home" end) as $role |
    ($row.eligible[2:4][] | select($row.conditions_by_span[.start|tostring].activity=="neutral")) as $witness |
    need($row.prompt[$witness.start:$witness.end+1]==$row[$role] and
      ($witness.section_start==$row.bounds.home[1]+1)==($row.placement=="late");
      "Protected witness is not a token-exact same-fact clause or matched adjacency: "+$row.id) |
    if $row.placement=="late" then {start:$witness.section_start,end:($witness.end+1),role:$role} else null end
  else null end) as $adjacent |
  need($job.start<$row.current_user[0] and $row.current_user[0]<=$home.start and
       $job.start!=$home.start and $job.token==$home.token and
       $recorded[.id]=={id:.id,job:$job,home:$home,adjacent_fact:$adjacent};
       "Recorded same-token rival or adjacent fact has bad physical provenance: "+$row.id) |
  . + {adjacent_fact:$adjacent})

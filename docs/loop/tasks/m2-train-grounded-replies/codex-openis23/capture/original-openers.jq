# Locate both assertions on the observed physical tape using decoded byte pieces.
# The frozen script supplies user text. Only grading reads source spans or labels.
def need($ok;$msg): if $ok then . else error($msg) end;
def bytes($p): [.[] as $i | $p[$i][]] | implode;
def offsets($p): reduce .[] as $id ([0]; . + [.[-1] + ($p[$id]|length)]);
def only: if length==1 then .[0] else error("ambiguous or absent original byte occurrence") end;
def at($offsets;$byte): [$offsets|to_entries[]|select(.value==$byte)|.key]|only;

($pieces[0]) as $table | ($manifest[0]|INDEX(.id)) as $design |
($references[0]|INDEX(.id)) as $history | ($sources[0]|INDEX(.id)) as $span |
($conditions[0]|INDEX(.id)) as $bounds |
[.rows[] | . as $row | .id as $id | .prompt as $tape |
 $design[$id] as $case | $history[$id] as $ref | $span[$id].job as $job |
 $bounds[$id].current_user as [$u0,$u1] | $ref.first_prompt as $first |
 ($first|bytes($table)) as $f | ($first|offsets($table)) as $fo |
 ($tape[$u0:$u1]) as $current | ($current|bytes($table)) as $c |
 ($current|offsets($table)) as $co | $case.neutral as $neutral |
 ("My current job is "+$case.job_value+".") as $declaration |
 ($f|indices($declaration)|only) as $b |
 (at($fo;$b+("My current"|length))) as $j |
 (at($fo;$b+("My current job"|length))) as $i |
 (at($fo;$b+("My current job is"|length))) as $v |
 ($c|indices(" "+$neutral)|only) as $n |
 (at($co;$n+1+($neutral|indices(" is")|only))+$u0) as $ni |
 [at($co;$n)+$u0,at($co;$n+1+($neutral|length))+$u0] as $nb |
 need($ref.first_user==$declaration and $case.turns==[$ref.first_user,$ref.second_user] and
      $tape[:($first|length)]==$first and
      $tape[($first|length):$ref.history_tokens]==$ref.first_reply and
      ($f[:$b]|endswith("User: ")) and $f[($b+($declaration|length)):]=="\nAssistant:" and
      $c==" "+$ref.second_user and $neutral=="The ink is dry.";"role or envelope mismatch") |
 need($j+1==$i and $i+1==$v and $tape[$j]==1541 and $tape[$i]==435 and
      ([$tape[$j]]|bytes($table))==" job" and ([$tape[$i]]|bytes($table))==" is" and
      $row.job_entry_start==$v and $job.value_start==$v and $tape[$v:$job.value_end]==$job.ids and
      ($tape[$v:$job.value_end]|bytes($table))==" "+$case.job_value and
      $tape[$job.value_end]==16;"original job source address mismatch") |
 need($ni!=$i and $ni>=$nb[0] and $ni<$nb[1];"invalid neutral region") |
 need(($current|indices([435]))==[($ni-$u0)] and $tape[$ni]==$tape[$i] and
      ($tape[$nb[0]:$nb[1]]|bytes($table))==" "+$neutral;"neutral same-token control mismatch") |
 {id:$id,job_at:$j,job_token:$tape[$j],is_at:$i,is_token:$tape[$i],
  value_at:$v,value_token:$tape[$v],neutral_is_at:$ni,neutral_is_token:$tape[$ni],
  current_user:[$u0,$u1],neutral_bounds:$nb}]
| need(length==128 and (map(.id)|unique|length)==128;"incomplete opener witnesses")

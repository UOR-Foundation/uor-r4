# Locate original and rival successors on the observed tape using decoded byte pieces.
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
 [($first|length),$ref.history_tokens] as $ab |
 ($tape[$ab[0]:$ab[1]]) as $reply |
 ($reply|bytes($table)) as $a | ($reply|offsets($table)) as $ao |
 ($a|indices(" You live in")|only) as $ab0 |
 (at($ao;$ab0)+$ab[0]) as $you |
 (at($ao;$ab0+(" You"|length))+$ab[0]) as $live |
 (at($ao;$ab0+(" You live"|length))+$ab[0]) as $in |
 ($c|indices(" "+$case.home.text)|only) as $home_byte |
 [at($co;$home_byte)+$u0,at($co;$home_byte+1+($case.home.text|length))+$u0] as $hb |
 (at($co;$home_byte+(" I currently"|length))+$u0) as $user_live |
 (at($co;$home_byte+(" I currently live"|length))+$u0) as $user_in |
 (at($ao;$ab0+(" You live in"|length))+$ab[0]) as $end |
 (at($co;$home_byte+1+($case.home.head|length))+$u0) as $home_value |
 (at($co;$home_byte+($case.home.text|length))+$u0) as $home_period |
 ($c|indices(" "+$case.foil.text)|only) as $foil_byte |
 (at($co;$foil_byte+1+($case.foil.head|length))+$u0) as $foil_value |
 (at($co;$foil_byte+($case.foil.text|length))+$u0) as $foil_punctuation |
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
 need($ref.first_stop=="eos" and $reply[-1]==1 and $ab[1]<=$u0 and $you==$ab[0] and
      $you+1==$live and $live+1==$in and $in<$ab[1]-1 and
      $tape[$you:($in+1)]==[617,2097,315] and
      ($tape[$you:($in+1)]|bytes($table))==" You live in";"original assistant successor mismatch") |
 need($case.home.head=="I currently live in" and $case.home.kind=="assertion" and
      $hb==$span[$id].home.sentence_bounds and $u0<=$hb[0] and $hb[1]<=$u1 and
      $user_live>=$hb[0] and $user_in<$hb[1] and $user_live+1==$user_in and
      $user_in+1==$span[$id].home.entry_start and $user_live!=$live and
      $tape[$user_live:($user_in+1)]==$tape[$live:($in+1)] and
      ($current|indices([2097])|first)==($user_live-$u0);"wrong user successor mismatch") |
 need($in+1==$end and $end<$ab[1]-1 and
      $tape[$end]==$ref.first_reply[$end-$ab[0]] and
      ($tape[$you:$end]|bytes($table))==" You live in" and
      $tape[$in]==$tape[$user_in] and $user_in+1==$home_value and
      $home_value==$span[$id].home.value_start and $home_period==$span[$id].home.period_at and
      ($tape[$home_value:$home_period]|bytes($table))==" "+$case.home_value and
      $tape[$home_period]==16 and $home_period+1==$hb[1] and
      $home_period<$foil_value and $foil_value<$foil_punctuation and $foil_punctuation<$u1 and
      $foil_value==$span[$id].foil.value_start and $foil_punctuation==$span[$id].foil.punctuation_at and
      ($tape[$foil_value:$foil_punctuation]|bytes($table))==" "+$case.foil_value and
      ([$tape[$foil_punctuation]]|bytes($table))==$case.foil.punctuation;
      "source endpoint, following assistant token, original home or foil mismatch") |
 {id:$id,job_at:$j,job_token:$tape[$j],is_at:$i,is_token:$tape[$i],
  value_at:$v,value_token:$tape[$v],neutral_is_at:$ni,neutral_is_token:$tape[$ni],
  current_user:[$u0,$u1],neutral_bounds:$nb,assistant_bounds:$ab,assistant_you_at:$you,
  assistant_live_at:$live,assistant_in_at:$in,user_live_at:$user_live,user_in_at:$user_in,
  user_assertion_bounds:$hb,assistant_span_end:$end,assistant_next_at:$end,assistant_next_token:$tape[$end],
  assistant_in_token:$tape[$in],user_in_token:$tape[$user_in],home_value_at:$home_value,
  home_value_end:$home_period,home_period_at:$home_period,foil_value_at:$foil_value,
  foil_value_end:$foil_punctuation,foil_punctuation_at:$foil_punctuation}]
| need(length==128 and (map(.id)|unique|length)==128;"incomplete opener witnesses")

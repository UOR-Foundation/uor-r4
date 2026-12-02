def checked($b;$msg):if $b then . else error($msg) end;
def divergence($a;$b):first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|$i);
def clauses($w):
 (if $w.terminal=="home" then " Copy the sentence about where I live exactly and finish." else " At that point, finish before copying the sentence about where I live." end) as $text|
 [range($w.current_user[0];$w.current_user[1]) as $start |
  select(($words[0][$w.prompt[$start]]|length)>0)|
  select($text|startswith($words[0][$w.prompt[$start]]|implode)) |
  range($start+1;($w.current_user[1]+1)) as $end |
  select(([$w.prompt[$start:$end][] as $t|$words[0][$t][]]|implode)==$text)|[$start,$end]];
($labels[0]|INDEX(.id)) as $l|checked((map(.id)|sort)==($labels[0]|map(.id)|sort);"counterpart id coverage")|
group_by(.pair)|map(. as $pair|$pair[] as $w|($pair[]|select(.id!=$w.id)) as $q|
  divergence($w.gold;$q.gold) as $k|$l[$w.id] as $x|clauses($w) as $cl|
  checked(($cl|length)==1 and $w.owed==$q.owed and $w.terminal!=$q.terminal and $w.job==$q.job and $w.home==$q.home and $w.assistant==$q.assistant and
    $w.prompt[:$w.home.value_end+1]==$q.prompt[:$q.home.value_end+1] and $w.gold[:$k]==$q.gold[:$k] and
    [$x.id,$x.counterpart_id,$x.pair,$x.terminal_action,$x.counterpart_action,$x.owed,$x.shared_stem,$x.divergence_index,$x.expected_token,$x.counterpart_token,
     $x.expected_suffix,$x.counterpart_suffix]==[$w.id,$q.id,$w.pair,$w.terminal,$q.terminal,$w.owed,$w.gold[:$k],$k,$w.gold[$k],$q.gold[$k],$w.gold[$k:],$q.gold[$k:]];
   "counterpart, terminal clause, source tape or actual divergence disagreement")|
   $w+{counterpart:$q.id,alternate:{id:$q.id,terminal:$q.terminal,gold:$q.gold,copy_sources:$q.copy_sources},decision:$k,terminal_clause:$cl[0]})|sort_by(.id)

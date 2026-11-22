def firstdiff($a;$b):[range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|$i]|first;
($g[0]|INDEX(.id)) as $gs|
[.[]|. as $r|$gs[.id] as $g|select($g.intent!=$intent)|
 .baseline.passes[-1] as $p|firstdiff($p.reply;$g.gold) as $i|
 {intent:$g.intent,exact:($p.reply==$g.gold and $p.terminal=="eos"),wrong:(if $i==null then null else
   {index:$i,expected:$g.gold[$i],actual:$p.reply[$i]} end)}]|
 {n:length,exact:(map(select(.exact))|length),wrong:(map(.wrong)|group_by(.)|map({value:.[0],n:length}))}

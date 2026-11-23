def view: {exact,exact_physical,wrong,reply,terminal,first_two,opener_ok,opening_role,branch_ok,
           slots:(.slots|map({role,text,physical,start,end}))};
. as [$primary,$independent] |
($primary|INDEX(.id)) as $by_id |
if ($primary|length)!=($by_id|length) or ($primary|length)!=($independent|length) then error("primary census") else . end |
[["current","bound","job","home","correct","swapped"][] as $arm |
 [$independent[] as $ours | $by_id[$ours.id] as $p |
  ($p.arms[$arm]|map(view)) as $theirs |
  ($ours.arms[$arm]|map(view)) as $verified |
  select([$p.order,$p.mention_first,$p.mention_pair,$p.order_pair,$p.owed,$p.terminal_action]
      !=[$ours.order,$ours.mention_first,$ours.mention_pair,$ours.order_pair,$ours.owed,$ours.terminal_action]
      or $theirs!=$verified) |
  {id:$ours.id, fields:[
   range(0;([$theirs,$verified]|map(length)|max)) as $i |
   ((($theirs[$i] // {})+($verified[$i] // {}))|keys) as $keys |
   {phase:$i, fields:[$keys[]|select($theirs[$i][.]!=$verified[$i][.])]}] }
 ] as $diff |
 {arm:$arm,cases:($independent|length),mismatches:$diff}]

def view: {exact,exact_physical,wrong,reply,terminal,first_two,opener_ok,branch_ok,
           slots:(.slots|map({role,text,physical,start,end}))};
. as [$primary,$independent] |
($primary|INDEX(.id)) as $by_id |
if ($primary|length)!=($by_id|length) or ($primary|length)!=($independent|length)
then error("primary case census") else . end |
[["native","force_true","force_false","correct","swapped"][] as $arm |
 [$independent[] as $ours | $by_id[$ours.id] as $p |
  ($p.arms[$arm]|map(view)) as $theirs |
  ($ours.arms[$arm]|map(view)) as $verified |
  select([$p.order,$p.owed,$p.terminal_action,$p.repeat_wording,$p.repeat_pair,$p.wording_group]
       !=[$ours.order,$ours.owed,$ours.terminal_action,$ours.repeat_wording,$ours.repeat_pair,$ours.wording_group]
      or $theirs!=$verified) |
  {id:$ours.id,fields:[range(0;([$theirs,$verified]|map(length)|max)) as $i |
     ((($theirs[$i] // {})+($verified[$i] // {}))|keys) as $keys |
     {phase:$i,fields:[$keys[]|select($theirs[$i][.]!=$verified[$i][.])]}]}
 ] as $diff |
 {arm:$arm,cases:($independent|length),mismatches:$diff}]

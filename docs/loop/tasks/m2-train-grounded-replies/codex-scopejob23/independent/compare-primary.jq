def normalize:
  {exact,exact_physical,wrong,reply,terminal,first_two,opener_ok,branch_ok,
   retry:(if has("retry") then .retry else .retried_pass end),discarded,
   pending,slots:(.slots | map({role,text,physical,start,end}))};
. as [$primary,$independent] |
($primary|INDEX(.id)) as $refs |
if ($primary|length)!=($refs|length) or ($primary|length)!=($independent|length)
then error("primary case census") else . end |
["baseline","scope","job","both","correct","swapped","force_true","force_false"] |
map(. as $arm |
  {arm:$arm,cases:($independent|length),
   mismatches:[$independent[] as $our |
      ($our.arms[$arm]|map(normalize)) as $a |
      (($refs[$our.id].arms[$arm]//[])|map(normalize)) as $b |
      select($a!=$b) |
      {id:$our.id, fields:([range(0;([($a|length),($b|length)]|max)) as $i |
        ((($a[$i]//{})+($b[$i]//{}))|keys[]) as $k |
        select($a[$i][$k]!=$b[$i][$k]) | [$i,$k]])}]})

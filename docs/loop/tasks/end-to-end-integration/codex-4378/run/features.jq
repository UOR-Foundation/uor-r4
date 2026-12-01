. as $raw
| if ($cases|length)!=2*length then error("wrong number of cases") else . end
| [range(0; $cases|length) as $i |
    $cases[$i] as $row | $raw[($i/2|floor)] as $pair | ($i%2==0) as $stop |
    $pair[if $stop then "a" else "b" end] as $d |
    ($row.emitted_ids|length) as $n |
    ($row.prompt_ids + (if $time=="late" then $row.emitted_ids else [] end)) as $prefix |
    ($d.native.after.carry[-1]) as $carry |
    if $row.id!=2*$row.pair-(if $stop then 1 else 0 end)
       or $row.pair!=$pair.pair_id or $row.condition!=(if $stop then "stop" else "continue" end)
       or $n==0 or $d.row.prefix!=$prefix or $row.expected_ids[:$n]!=$row.emitted_ids
       or $d.row.expected!=$row.expected_ids[$n:] or $d.native.after.tokens_seen!=($prefix|length)
       or $d.native.before.tokens_seen!=($prefix|length)-1 or ($carry|length)!=512
       or any($carry[]; type!="number" or floor!=. or . < -4194304 or .>4194304)
       or (($d.row.expected[0]==1)!=$stop) or $row.expected_ids[-1]!=1 or ($row.expected_ids|length)>=128
    then error("capture/role/target/feature mismatch at row "+($row.id|tostring)) else
       {id:$row.id,pair:$row.pair,condition:$row.condition,partition:$row.split,
        carry:$carry,native:$d.native.first.greedy_token,position:($prefix|length),time:$time}
    end ]

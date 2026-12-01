# Validate the complete two-sided tape before extracting the one registered projection.
. as $raw
| if ($cases|length)!=2*length then error("wrong number of cases") else . end
| [range(0; $cases|length) as $i |
    $cases[$i] as $row | $raw[($i/2|floor)] as $pair | ($i%2==0) as $stop |
    $pair[if $stop then "a" else "b" end] as $d |
    ($row.prompt_ids + $row.emitted_ids) as $prefix | ($row.emitted_ids|length) as $n |
    ($d.native.after.carry[-1]) as $carry |
    if $row.id!=$i+1 or $row.pair!=$pair.pair_id or $row.condition!=(if $stop then "stop" else "continue" end)
       or $n==0 or $d.row.prefix!=$prefix or $row.expected_ids[:$n]!=$row.emitted_ids
       or $d.row.expected!=$row.expected_ids[$n:] or $d.native.after.tokens_seen!=($prefix|length)
       or $d.native.before.tokens_seen!=($prefix|length)-1 or ($carry|length)!=512
       or any($carry[]; type!="number" or floor!=. or . < -4194304 or .>4194304)
       or (($d.row.expected[0]==1)!=$stop) or $row.expected_ids[-1]!=1 or ($row.expected_ids|length)>=128
    then error("capture/role/target/feature mismatch at row "+($i|tostring)) else
       {id:($base+$row.id),pair:$row.pair,condition:$row.condition,partition:($row.split//$panel),
        carry:$carry,native:$d.native.first.greedy_token,panel:$panel}
    end ]

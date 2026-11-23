($graded[0]|INDEX(.id)) as $g|
[range(0;4) as $i|["baseline","native","allow","block"][$i] as $arm|.[$i][]|
 . as $r|$g[.id].arms[$arm][-1] as $v|{id,arm,
 ok:($v!=null and $v.consumption.consumed_bit==$r.read and $v.gate_offset==$r.gate and
     $v.first_after_gate.emitted==$r.actual and $v.wrong==$r.wrong and $v.exact_physical==$r.exact)}]|
{cases_arms:length,disagreements:map(select(.ok|not))}

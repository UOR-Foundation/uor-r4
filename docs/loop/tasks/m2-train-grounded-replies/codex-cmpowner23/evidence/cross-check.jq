($graded[0]|INDEX(.id)) as $g|
["baseline","owner","supply","both","wrong","owner_wrong"] as $names|
[range(0;6) as $i|$names[$i] as $a|.[$i][]|. as $r|$g[.id].arms[$a][-1] as $v|
 {id,arm:$a,ok:($v!=null and $v.consumption.consumed_bit==$r.read and $v.gate_offset==$r.gate
 and $v.first_after_gate.emitted==$r.actual and $v.wrong==$r.wrong and $v.exact_physical==$r.exact)}]|
{cases_arms:length,disagreements:map(select(.ok|not))}

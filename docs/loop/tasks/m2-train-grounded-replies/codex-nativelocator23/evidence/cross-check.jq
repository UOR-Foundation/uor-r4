($graded[0]|INDEX(.id)) as $g |
[range(0;4) as $i | ["positional","content","command","other"][$i] as $arm |
 .[$i][]|. as $a|$g[.id].arms[$arm][-1] as $b|
 {arm,id,ok:($b!=null and $a.read==$b.consumption.consumed_bit and $a.wrong==$b.wrong
   and $a.exact==$b.exact_physical and $a.actual==$b.first_after_gate.emitted and $a.gate==$b.gate_offset
   and ($a.retry>0)==$b.retry)}]|
{comparisons:length,disagreements:map(select(.ok|not))}

($scored[0]|INDEX(.id)) as $rows |
[range(0;3) as $i | ["native","correct","neutral"][$i] as $arm | .[$i][] |
 . as $a | $rows[.id].arms[$arm] as $passes | $passes[-1] as $b |
 {id,arm:$arm,ok:($b!=null and $a.exact==$b.exact_physical and $a.wrong==$b.wrong
    and $a.gate==$b.gate_offset and $a.expected==$b.gate_expected and $a.actual==$b.first_after_gate
    and $a.read==$b.pending.reader_inference.consumption.consumed_bit and $a.retries==(($passes|length)-1))}] |
{rows:length,disagreements:map(select(.ok|not))}

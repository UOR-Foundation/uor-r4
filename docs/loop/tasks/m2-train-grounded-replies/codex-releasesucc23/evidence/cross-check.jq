($graded[0].cases|INDEX(.id)) as $grade |
[.[][] | . as $r | $grade[.id].arms[$r.arm] as $g |
 range(0;([$r.passes,$g]|map(length)|max)) as $i | $r.passes[$i] as $x | $g[$i] as $y |
 {id,arm:$r.arm,attempt:$i,agree:($x!=null and $y!=null and
  $x.read==$y.consumed and $x.i==$y.gate_offset and
  $x.actual==$y.first_after_gate.emitted and $x.wrong==$y.first_wrong and $x.physical==$y.first_physical_exact)}] |
{attempt_arm_pairs:length,disagreements:map(select(.agree|not))}
